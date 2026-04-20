"""
COS — Ingestion Pipeline Service
The most critical service in the system.

Flow:
  Upload → Format Detection → Text Extraction →
  Domain Classification → NER → Coreference Resolution →
  Entity Linking → Relation Extraction →
  Graph Writing → Tunnel Discovery → Insight Queuing

Philosophy:
  Zero-LLM fast path for 80% of content (spaCy + regex).
  Claude API only for ambiguous classification and high-value extraction.
"""

import re
import uuid
import asyncio
from datetime import datetime
from typing import List, Dict, Any, Optional, Tuple
from pathlib import Path

import spacy
from rapidfuzz import fuzz, process
from sqlalchemy.ext.asyncio import AsyncSession

from app.core.config import settings
from app.core.graph_db import upsert_node, upsert_edge, discover_tunnels
from app.models.models import SourceFile, ExtractedFact, IngestionStatus, DomainEnum

from app.services.intelligence.insight_engine import queue_insight_generation
from app.utils.storage import upload_to_r2


# Load spaCy model once at module level
try:
    nlp = spacy.load("en_core_web_trf")   # transformer model for quality
except OSError:
    nlp = spacy.load("en_core_web_sm")    # fallback


# ─────────────────────────────────────────────
# MAIN PIPELINE ENTRY POINT
# ─────────────────────────────────────────────

async def run_ingestion_pipeline(
    user_id: str,
    file_id: str,
    file_path: str,
    filename: str,
    db: AsyncSession,
) -> Dict[str, Any]:
    """
    Full ingestion pipeline. Called by Celery worker.
    Returns summary of what was added to the graph.
    """
    from app.models.models import SourceFile

    file_record = await db.get(SourceFile, file_id)
    if not file_record:
        raise ValueError(f"File {file_id} not found")

    summary = {
        "file_id": file_id,
        "facts_extracted": 0,
        "nodes_created": 0,
        "edges_created": 0,
        "tunnels_discovered": 0,
        "insights_queued": 0,
    }

    try:
        # ── Step 1: Update status → reading
        await _update_status(db, file_record, IngestionStatus.reading)

        # ── Step 2: Parse file to text
        parsed = await parse_file(file_path, filename)
        text = parsed["text"]
        metadata = parsed.get("metadata", {})

        if not text or len(text.strip()) < 20:
            await _update_status(db, file_record, IngestionStatus.failed,
                                 "Could not extract readable text from file.")
            return summary

        # Store text preview
        file_record.extracted_text_preview = text[:500]

        # ── Step 3: Classify domain
        await _update_status(db, file_record, IngestionStatus.classifying)

        domain, confidence = await classify_domain(text, filename)
        file_record.domain = domain
        file_record.classification_confidence = confidence

        # ── Step 4: Extract facts
        await _update_status(db, file_record, IngestionStatus.extracting)

        if confidence >= settings.ZERO_LLM_CONFIDENCE_THRESHOLD:
            # Fast path — no LLM needed
            facts = extract_facts_fast(text, domain, nlp)
        else:
            # LLM path — ambiguous content
            facts = await extract_facts_llm(text, domain, filename)

        # ── Step 5: Link entities to existing graph nodes
        await _update_status(db, file_record, IngestionStatus.connecting)

        linked_facts = await link_entities(user_id, facts, domain, db)

        # ── Step 6: Write facts to PostgreSQL
        fact_objects = []
        for fact in linked_facts:
            fact_obj = ExtractedFact(
                id=uuid.uuid4(),
                user_id=user_id,
                source_file_id=file_id,
                head_entity=fact["head"],
                head_node_id=fact.get("head_node_id"),
                relation=fact["relation"],
                tail_entity=fact["tail"],
                tail_node_id=fact.get("tail_node_id"),
                domain=domain,
                confidence=fact.get("confidence", 0.7),
                source_text=fact.get("source_text", ""),
                extraction_method=fact.get("method", "spacy"),
                is_temporal=fact.get("is_temporal", False),
                valid_from=fact.get("valid_from"),
            )
            db.add(fact_obj)
            fact_objects.append(fact_obj)

        await db.flush()
        summary["facts_extracted"] = len(fact_objects)

        # ── Step 7: Write nodes and edges to Neo4j
        node_ids_created = set()
        for fact in linked_facts:
            # Head node
            head_node = await upsert_node(user_id, {
                "id": fact.get("head_node_id") or _make_node_id(fact["head"], domain),
                "label": fact["head"],
                "type": _infer_node_type(fact["head"], domain),
                "domain": domain,
                "description": fact.get("head_description", ""),
                "confidence": fact.get("confidence", 0.7),
                "source_ids": [file_id],
                "fact_count": 1,
            })
            node_ids_created.add(head_node["id"])

            # Tail node
            tail_node = await upsert_node(user_id, {
                "id": fact.get("tail_node_id") or _make_node_id(fact["tail"], domain),
                "label": fact["tail"],
                "type": _infer_node_type(fact["tail"], domain),
                "domain": domain,
                "description": "",
                "confidence": fact.get("confidence", 0.65),
                "source_ids": [file_id],
                "fact_count": 1,
            })
            node_ids_created.add(tail_node["id"])

            # Edge between them
            await upsert_edge(
                user_id=user_id,
                source_id=head_node["id"],
                target_id=tail_node["id"],
                relation=fact["relation"],
                weight=fact.get("confidence", 0.7),
                edge_type="semantic",
            )

        summary["nodes_created"] = len(node_ids_created)
        summary["edges_created"] = len(linked_facts)

        # ── Step 8: Ensure wing nodes exist for the domain
        await _ensure_wing_node(user_id, domain)

        # ── Step 9: Discover new tunnels
        tunnels = await discover_tunnels(user_id)
        new_tunnels = await _write_tunnel_nodes(user_id, tunnels, db)
        summary["tunnels_discovered"] = new_tunnels

        # ── Step 10: Queue insight generation (async, doesn't block)
        asyncio.create_task(
            queue_insight_generation(user_id, list(node_ids_created), domain)
        )
        summary["insights_queued"] = 1

        # ── Finalize
        file_record.fact_count = summary["facts_extracted"]
        file_record.node_count = summary["nodes_created"]
        file_record.edge_count = summary["edges_created"]
        file_record.tunnel_count = summary["tunnels_discovered"]
        file_record.processed_at = datetime.utcnow()
        await _update_status(db, file_record, IngestionStatus.done)
        await db.commit()

        return summary

    except Exception as e:
        await _update_status(db, file_record, IngestionStatus.failed, str(e))
        await db.commit()
        raise


# ─────────────────────────────────────────────
# FILE PARSERS DISPATCHER
# ─────────────────────────────────────────────

async def parse_file(file_path: str, filename: str) -> Dict[str, Any]:
    """Route to the right parser based on file extension."""
    ext = Path(filename).suffix.lower()

    if ext == ".pdf":
        return await _parse_pdf(file_path)
    elif ext in (".docx", ".doc"):
        return await _parse_docx(file_path)
    elif ext in (".xlsx", ".xls", ".csv"):
        return await _parse_spreadsheet(file_path)
    elif ext in (".txt", ".md"):
        return await _parse_text(file_path)
    elif ext in (".mp3", ".m4a", ".wav", ".ogg"):
        return await _parse_audio(file_path)
    elif ext in (".jpg", ".jpeg", ".png"):
        return await _parse_image(file_path)
    elif ext == ".json":
        return await _parse_json(file_path)   # WhatsApp export
    else:
        return await _parse_text(file_path)   # fallback


async def _parse_pdf(path: str) -> Dict:
    import pdfplumber
    text_parts = []
    metadata = {}
    with pdfplumber.open(path) as pdf:
        metadata["page_count"] = len(pdf.pages)
        if pdf.metadata:
            metadata.update(pdf.metadata)
        for page in pdf.pages:
            t = page.extract_text()
            if t:
                text_parts.append(t)
    return {"text": "\n".join(text_parts), "metadata": metadata}


async def _parse_docx(path: str) -> Dict:
    from docx import Document
    doc = Document(path)
    text = "\n".join(p.text for p in doc.paragraphs if p.text.strip())
    return {"text": text, "metadata": {}}


async def _parse_spreadsheet(path: str) -> Dict:
    import pandas as pd
    from pathlib import Path
    ext = Path(path).suffix.lower()
    if ext == ".csv":
        df = pd.read_csv(path)
    else:
        df = pd.read_excel(path)
    # Convert to readable text for NLP
    text = df.to_string(index=False, max_rows=500)
    # Also extract numeric summary
    numeric_summary = df.describe().to_string() if not df.empty else ""
    return {
        "text": f"{text}\n\nSummary:\n{numeric_summary}",
        "metadata": {"rows": len(df), "columns": list(df.columns)},
    }


async def _parse_text(path: str) -> Dict:
    with open(path, "r", encoding="utf-8", errors="ignore") as f:
        return {"text": f.read(), "metadata": {}}


async def _parse_audio(path: str) -> Dict:
    """Transcribe audio via OpenAI Whisper."""
    import openai
    client = openai.AsyncOpenAI(api_key=settings.OPENAI_API_KEY)
    with open(path, "rb") as f:
        result = await client.audio.transcriptions.create(
            model="whisper-1", file=f
        )
    return {"text": result.text, "metadata": {"source": "whisper_transcription"}}


async def _parse_image(path: str) -> Dict:
    """OCR via Claude vision."""
    import anthropic
    import base64
    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)
    with open(path, "rb") as f:
        img_data = base64.standard_b64encode(f.read()).decode("utf-8")
    ext = Path(path).suffix.lstrip(".")
    mime = f"image/{'jpeg' if ext == 'jpg' else ext}"
    resp = await client.messages.create(
        model=settings.ANTHROPIC_MODEL,
        max_tokens=2000,
        messages=[{
            "role": "user",
            "content": [
                {"type": "image", "source": {"type": "base64", "media_type": mime, "data": img_data}},
                {"type": "text", "text": "Extract all readable text from this image. Return only the text content, nothing else."}
            ]
        }]
    )
    return {"text": resp.content[0].text, "metadata": {"source": "claude_ocr"}}


async def _parse_json(path: str) -> Dict:
    """Parse WhatsApp chat export JSON or generic JSON data."""
    import json
    try:
        with open(path, "r", encoding="utf-8") as f:
            data = json.load(f)
            
        # Detect WhatsApp export format
        if isinstance(data, list) and len(data) > 0:
            # Check if it's the standard WhatsApp JSON export format
            sample = data[0]
            if isinstance(sample, dict) and ("message" in sample or "text" in sample):
                messages = []
                for m in data:
                    sender = m.get("from") or m.get("sender") or "System"
                    content = m.get("message") or m.get("text") or ""
                    timestamp = m.get("timestamp") or ""
                    
                    if content:
                        # Clean up formatting for NLP
                        msg_str = f"[{timestamp}] {sender}: {content}" if timestamp else f"{sender}: {content}"
                        messages.append(msg_str)
                
                return {
                    "text": "\n".join(messages), 
                    "metadata": {
                        "source": "whatsapp_export",
                        "message_count": len(messages)
                    }
                }
        
        # Generic JSON fallback
        return {
            "text": json.dumps(data, indent=2), 
            "metadata": {"source": "json_generic"}
        }
    except Exception as e:
        return {"text": "", "metadata": {"error": str(e)}}


# ─────────────────────────────────────────────
# DOMAIN CLASSIFIER
# ─────────────────────────────────────────────

# Keyword signatures per domain — zero-LLM fast path
DOMAIN_KEYWORDS = {
    DomainEnum.finance: [
        "income", "salary", "revenue", "expense", "budget", "invoice",
        "payment", "bank", "account", "transfer", "balance", "naira",
        "ngn", "cost", "profit", "loss", "tax", "investment", "savings",
        "receipt", "transaction", "debit", "credit", "₦", "$", "price"
    ],
    DomainEnum.projects: [
        "project", "task", "deliverable", "deadline", "milestone", "sprint",
        "feature", "build", "deploy", "client", "scope", "roadmap",
        "trello", "notion", "github", "jira", "launch", "release", "v1"
    ],
    DomainEnum.goals: [
        "goal", "vision", "mission", "purpose", "intention", "want to",
        "plan to", "aspire", "dream", "target", "objective", "strategy",
        "growth", "achieve", "by 2025", "by 2026", "life plan"
    ],
    DomainEnum.people: [
        "meeting with", "talked to", "introduction", "colleague", "client",
        "contact", "relationship", "follow up", "linkedin", "whatsapp",
        "phone call", "friend", "partner", "collaborator", "team"
    ],
    DomainEnum.personal: [
        "prayer", "faith", "journal", "reflection", "gratitude", "feeling",
        "health", "exercise", "diet", "sleep", "mental", "therapy",
        "personal", "family", "values", "purpose", "spiritual"
    ],
    DomainEnum.knowledge: [
        "research", "notes", "learning", "study", "article", "paper",
        "concept", "theory", "definition", "explanation", "summary",
        "course", "book", "tutorial", "documentation", "wiki"
    ],
}


async def classify_domain(
    text: str, filename: str
) -> Tuple[DomainEnum, float]:
    """
    Zero-LLM domain classification using keyword scoring.
    Falls back to Claude if no domain scores above threshold.
    """
    text_lower = text.lower()
    fname_lower = filename.lower()
    combined = text_lower[:3000] + " " + fname_lower

    scores: Dict[DomainEnum, float] = {}
    for domain, keywords in DOMAIN_KEYWORDS.items():
        text_hits = sum(1 for kw in keywords if kw in text_lower[:3000])
        fname_hits = sum(1 for kw in keywords if kw in fname_lower)
        hits = text_hits + (fname_hits * 3)
        scores[domain] = hits / len(keywords)

    best_domain = max(scores, key=scores.get)
    best_score = scores[best_domain]

    if best_score >= 0.08:
        # Enough signal — no LLM needed
        confidence = min(0.95, 0.5 + best_score * 5)
        return best_domain, confidence

    # Ambiguous — ask Claude
    return await _classify_domain_llm(text[:1500], filename)


async def _classify_domain_llm(text: str, filename: str) -> Tuple[DomainEnum, float]:
    from app.core.llm import llm
    
    # If no LLM available, default to personal
    if not llm.available:
        return DomainEnum.personal, 0.4
        
    domains_list = [d.value for d in DomainEnum if d != DomainEnum.mixed]

    system = """You classify personal documents into life domains.
Respond ONLY with JSON: {"domain": "<domain>", "confidence": <0.0-1.0>}
No other text."""

    user_msg = f"Filename: {filename}\n\nContent preview:\n{text[:1500]}\n\nDomains: {domains_list}"
    
    result = await llm.complete_json(system, user_msg, max_tokens=100)
    
    if result and "domain" in result and "confidence" in result:
        try:
            return DomainEnum(result["domain"]), float(result["confidence"])
        except ValueError:
            pass
            
    return DomainEnum.personal, 0.4


# ─────────────────────────────────────────────
# FACT EXTRACTION — FAST PATH (spaCy)
# ─────────────────────────────────────────────

RELATION_PATTERNS = {
    DomainEnum.finance: [
        (r"([\w\s]+?)\s+(?:earned|received|paid|spent|costs?|charges?)\s+([\w\s₦$,\.]+)",
         "FINANCIAL_TRANSACTION"),
        (r"(income|revenue|salary|profit)\s+(?:of|is|was|:)\s*([\w\s₦$,\.]+)",
         "HAS_AMOUNT"),
        (r"([\w\s]+?)\s+(?:account|bank)\s+(?:balance|statement)\s*:?\s*([\w\s₦$,\.]+)",
         "ACCOUNT_BALANCE"),
    ],
    DomainEnum.projects: [
        (r"([\w\s]+?)\s+(?:project|task|feature)\s+(?:is|was|will be)\s+([\w\s]+)",
         "PROJECT_STATUS"),
        (r"([\w\s]+?)\s+(?:due|deadline|by)\s+([\w\s,]+\d{4})",
         "HAS_DEADLINE"),
        (r"([\w\s]+?)\s+(?:depends on|requires|needs)\s+([\w\s]+)",
         "DEPENDS_ON"),
    ],
    DomainEnum.goals: [
        (r"(?:want to|plan to|goal is to|intend to)\s+([\w\s]+?)(?:\s+by\s+([\w\s]+))?",
         "WANTS_TO_ACHIEVE"),
        (r"([\w\s]+?)\s+(?:vision|mission|purpose)\s*:?\s*([\w\s,\.]+)",
         "HAS_VISION"),
    ],
    DomainEnum.people: [
        (r"([\w\s]+?)\s+(?:works? at|is at|joined)\s+([\w\s]+)",
         "WORKS_AT"),
        (r"([\w\s]+?)\s+(?:introduced me to|referred|connected me with)\s+([\w\s]+)",
         "INTRODUCED_TO"),
    ],
}


def extract_facts_fast(
    text: str, domain: DomainEnum, nlp_model
) -> List[Dict[str, Any]]:
    """
    Fast extraction using spaCy NER + regex patterns.
    No LLM call. Handles ~80% of documents.
    """
    facts = []
    doc = nlp_model(text[:50000])   # token limit

    # ── NER-based facts
    entities = [(ent.text.strip(), ent.label_) for ent in doc.ents
                if len(ent.text.strip()) > 1]

    # Build co-occurrence facts from sentence-level entity pairs
    for sent in doc.sents:
        sent_ents = [ent for ent in sent.ents if len(ent.text.strip()) > 1]
        for i, ent_a in enumerate(sent_ents):
            for ent_b in sent_ents[i+1:]:
                if ent_a.label_ != ent_b.label_:
                    facts.append({
                        "head": ent_a.text.strip(),
                        "relation": _infer_relation(ent_a.label_, ent_b.label_, domain),
                        "tail": ent_b.text.strip(),
                        "confidence": 0.65,
                        "method": "spacy_cooccurrence",
                        "source_text": sent.text.strip()[:300],
                        "is_temporal": ent_b.label_ in ("DATE", "TIME"),
                    })

    # ── Regex pattern facts (domain-specific)
    for pattern, relation in RELATION_PATTERNS.get(domain, []):
        for match in re.finditer(pattern, text, re.IGNORECASE):
            groups = [g.strip() for g in match.groups() if g and g.strip()]
            if len(groups) >= 2:
                facts.append({
                    "head": groups[0][:200],
                    "relation": relation,
                    "tail": groups[1][:200],
                    "confidence": 0.78,
                    "method": "regex",
                    "source_text": match.group(0)[:300],
                })

    # Deduplicate
    seen = set()
    unique_facts = []
    for f in facts:
        key = f"{f['head'].lower()}|{f['relation']}|{f['tail'].lower()}"
        if key not in seen:
            seen.add(key)
            unique_facts.append(f)

    return unique_facts[:200]   # cap per file


# ─────────────────────────────────────────────
# FACT EXTRACTION — LLM PATH (Claude)
# ─────────────────────────────────────────────

async def extract_facts_llm(
    text: str, domain: DomainEnum, filename: str
) -> List[Dict[str, Any]]:
    """
    High-quality extraction via LLM API.
    Used for ambiguous documents or complex structures.
    Returns structured triples.
    """
    from app.core.llm import llm
    
    if not llm.available:
        return []

    system = """You are a fact extraction engine for a personal knowledge graph.
Extract semantic triples from the document.

Return ONLY a JSON array of facts, no other text:
[
  {
    "head": "entity name",
    "relation": "RELATION_TYPE",
    "tail": "entity or value",
    "confidence": 0.0-1.0,
    "source_text": "verbatim sentence this came from",
    "is_temporal": true/false
  }
]

Relation types to use: HAS_VALUE, BELONGS_TO, WORKS_ON, EARNED, SPENT,
CONNECTED_TO, ACHIEVED, WANTS_TO, SAID, CREATED, PART_OF, DEPENDS_ON,
HAPPENED_ON, OWNS, KNOWS, BELIEVES, PLANS_TO

Be precise. Extract 10-40 facts. Focus on what matters to the person."""

    user_msg = f"Domain: {domain.value}\nFile: {filename}\n\nContent:\n{text[:6000]}"
    
    facts = await llm.complete_json(system, user_msg, max_tokens=4000)
    
    if isinstance(facts, list):
        return [f for f in facts if all(k in f for k in ("head", "relation", "tail"))]
        
    return []


# ─────────────────────────────────────────────
# ENTITY LINKER
# ─────────────────────────────────────────────

async def link_entities(
    user_id: str,
    facts: List[Dict],
    domain: DomainEnum,
    db: AsyncSession,
) -> List[Dict]:
    """
    Link extracted entities to existing graph nodes.
    Prevents duplicate nodes for the same real-world entity.
    e.g. "Anthropic Inc", "Anthropic", "anthropic" → same node.
    """
    from app.core.graph_db import get_nodes
    existing_nodes = await get_nodes(user_id, domain=domain.value)
    node_labels = {n["label"].lower(): n["id"] for n in existing_nodes}

    for fact in facts:
        for field in ("head", "tail"):
            label = fact[field].strip()
            label_lower = label.lower()
            
            # Exact match (case-insensitive)
            if label_lower in node_labels:
                fact[f"{field}_node_id"] = node_labels[label_lower]
                continue
            
            # Fuzzy match Stage 5 logic: 
            # 1. Substring match (Fast)
            # 2. Levenshtein fuzzy match (High performance with rapidfuzz)
            # Threshold ~85% as per architectural principles
            
            matched_id = None
            
            # Substring match
            for existing_label, existing_id in node_labels.items():
                if (label_lower in existing_label or existing_label in label_lower) and \
                        len(label_lower) > 3:
                    matched_id = existing_id
                    break
            
            if not matched_id and node_labels:
                # Levenshtein distance matching
                best_match = process.extractOne(
                    label_lower, 
                    node_labels.keys(), 
                    scorer=fuzz.WRatio
                )
                
                if best_match and best_match[1] >= 85:
                    matched_id = node_labels[best_match[0]]
            
            if matched_id:
                fact[f"{field}_node_id"] = matched_id
            else:
                # New entity — generate a stable ID
                fact[f"{field}_node_id"] = _make_node_id(fact[field], domain)

    return facts


# ─────────────────────────────────────────────
# HELPERS
# ─────────────────────────────────────────────

def _make_node_id(label: str, domain: DomainEnum) -> str:
    slug = re.sub(r"[^a-z0-9]+", "-", label.lower().strip())[:50]
    return f"{domain.value}-{slug}"


def _infer_node_type(label: str, domain: DomainEnum) -> str:
    """Determine if a node should be a wing, room, or leaf."""
    wing_labels = ["goals", "finance", "projects", "people", "personal", "knowledge"]
    if label.lower() in wing_labels:
        return "wing"
    return "room"


def _infer_relation(label_a: str, label_b: str, domain: DomainEnum) -> str:
    """Map spaCy entity type pairs to relation names."""
    mapping = {
        ("PERSON", "ORG"): "WORKS_AT",
        ("PERSON", "MONEY"): "EARNED",
        ("ORG", "MONEY"): "HAS_VALUE",
        ("GPE", "ORG"): "LOCATED_IN",
        ("PERSON", "DATE"): "ACTIVE_ON",
        ("EVENT", "DATE"): "OCCURRED_ON",
        ("PRODUCT", "ORG"): "MADE_BY",
    }
    return mapping.get((label_a, label_b),
           mapping.get((label_b, label_a), "RELATED_TO"))


async def _ensure_wing_node(user_id: str, domain: DomainEnum):
    """Ensure the top-level wing node exists for each domain."""
    descriptions = {
        DomainEnum.goals:    "Your intentions, vision, and life purpose",
        DomainEnum.finance:  "Income, expenses, investments, and savings",
        DomainEnum.projects: "Active work, deliverables, and timelines",
        DomainEnum.people:   "Relationships, collaborators, and network",
        DomainEnum.personal: "Values, health, faith, and reflection",
        DomainEnum.knowledge:"Learning, notes, research, and ideas",
    }
    await upsert_node(user_id, {
        "id": domain.value,
        "label": domain.value.title(),
        "type": "wing",
        "domain": domain.value,
        "description": descriptions.get(domain, ""),
        "confidence": 1.0,
        "source_ids": [],
        "fact_count": 0,
    })


async def _write_tunnel_nodes(
    user_id: str, tunnels: List[Dict], db: AsyncSession
) -> int:
    """Create tunnel nodes and edges for newly discovered cross-domain connections."""
    count = 0
    for t in tunnels[:10]:   # max 10 new tunnels per ingestion pass
        tunnel_id = f"tunnel-{t['source_id'][:20]}-{t['target_id'][:20]}"
        tunnel_label = f"{t['source_label']} ↔ {t['target_label']}"

        await upsert_node(user_id, {
            "id": tunnel_id,
            "label": "Tunnel",
            "type": "tunnel",
            "domain": "tunnel",
            "description": f"{t['source_domain'].title()} ↔ {t['target_domain'].title()}: {tunnel_label}",
            "confidence": t["mutual_information"],
            "source_ids": [],
        })
        await upsert_edge(user_id, t["source_id"], tunnel_id,
                          "TUNNEL", t["mutual_information"], "tunnel")
        await upsert_edge(user_id, t["target_id"], tunnel_id,
                          "TUNNEL", t["mutual_information"], "tunnel")
        count += 1
    return count


async def _update_status(db, file_record, status: IngestionStatus,
                          error: str = None):
    file_record.status = status
    if error:
        file_record.error_message = error
    await db.flush()
