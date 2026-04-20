"""
COS — Conversation Engine
The Ask COS interface. Grounds every response in the user's
own knowledge graph. Uses AAAK wake-up + spreading activation
to build the perfect context window before calling Claude.
"""

import json
from typing import AsyncIterator, List, Dict, Optional
import anthropic

from app.core.config import settings
from app.core.graph_db import (
    get_nodes, get_edges, compute_spreading_activation, get_graph_stats
)
from app.services.intelligence.insight_engine import build_aaak_prompt


COS_SYSTEM_PROMPT = """You are COS — Cognitive Operating System.
You are a personal intelligence that has read and compiled everything 
this person has ever shared with you. You know their projects, finances, 
relationships, goals, values, and how their life has evolved.

Your job is to reflect their life back to them with insight, warmth, 
and specificity. Never be generic. Always draw from what you actually 
know about them. If you cite a fact, you know where it came from.

Rules:
- Speak warmly, like a trusted advisor who knows their whole story
- Be specific — reference actual nodes, projects, people, and numbers
- When you reference something from their graph, mention it naturally
- Never make up facts — only use what's in their context
- If they ask something you don't have data for, say so honestly
- Keep responses focused and actionable
- Never mention "nodes", "graph", "database" — say "your work", 
  "your records", "what you've shared with me"
"""


async def run_conversation(
    user_id: str,
    message: str,
    session_id: Optional[str] = None,
    history: Optional[List[Dict]] = None,
    stream: bool = True,
) -> AsyncIterator[str]:
    """
    Main conversation entry point.
    Builds context from the graph, then streams Claude's response.
    """
    # ── Step 1: Build AAAK wake-up (compressed world-state)
    aaak = await build_aaak_prompt(user_id)

    # ── Step 2: Extract query intent → find relevant nodes
    relevant_nodes = await _find_relevant_nodes(user_id, message)

    # ── Step 3: Build rich context from relevant nodes
    context = await _build_graph_context(user_id, relevant_nodes, message)

    # ── Step 4: Assemble system prompt with context
    full_system = f"""{COS_SYSTEM_PROMPT}

--- YOUR KNOWLEDGE STATE ---
{aaak}

--- RELEVANT CONTEXT FOR THIS QUERY ---
{context}

--- END CONTEXT ---
Answer the user's question using only what you know above.
Reference specific things from their life when relevant."""

    # ── Step 5: Build messages array
    messages = []
    if history:
        for msg in history[-10:]:   # last 10 turns
            messages.append({"role": msg["role"], "content": msg["content"]})
    messages.append({"role": "user", "content": message})

    # ── Step 6: Stream response
    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)

    if stream:
        async with client.messages.stream(
            model=settings.ANTHROPIC_MODEL,
            max_tokens=settings.LLM_MAX_TOKENS,
            system=full_system,
            messages=messages,
        ) as stream_obj:
            async for text in stream_obj.text_stream:
                yield text
    else:
        resp = await client.messages.create(
            model=settings.ANTHROPIC_MODEL,
            max_tokens=settings.LLM_MAX_TOKENS,
            system=full_system,
            messages=messages,
        )
        yield resp.content[0].text


async def _find_relevant_nodes(user_id: str, query: str) -> List[str]:
    """
    Find the most relevant nodes for a given query using:
    1. Keyword matching against node labels
    2. Spreading activation from matched nodes
    """
    all_nodes = await get_nodes(user_id)
    query_words = set(query.lower().split())

    # Score nodes by keyword overlap
    scored = []
    for node in all_nodes:
        label_words = set(node["label"].lower().split())
        desc_words = set(node.get("description", "").lower().split())
        overlap = len(query_words & (label_words | desc_words))
        if overlap > 0:
            scored.append((node["id"], overlap * node.get("confidence", 0.5)))

    scored.sort(key=lambda x: -x[1])
    seed_ids = [nid for nid, _ in scored[:5]]

    if not seed_ids:
        # No keyword match — return top confident nodes
        top = sorted(all_nodes, key=lambda n: n.get("confidence", 0), reverse=True)
        return [n["id"] for n in top[:8]]

    # Spread activation from seeds
    activation = await compute_spreading_activation(
        user_id, seed_ids, max_depth=2, decay=0.7
    )
    return list(activation.keys())[:20]


async def _build_graph_context(
    user_id: str,
    relevant_node_ids: List[str],
    query: str,
) -> str:
    """
    Build a rich but token-efficient context string from relevant nodes
    and their connections. This is what gets injected into the prompt.
    """
    all_nodes = await get_nodes(user_id)
    node_map = {n["id"]: n for n in all_nodes}

    context_parts = []

    # Add relevant nodes grouped by domain
    domain_nodes: Dict[str, List] = {}
    for nid in relevant_node_ids[:15]:
        node = node_map.get(nid)
        if not node or node.get("type") == "tunnel":
            continue
        domain = node.get("domain", "misc")
        if domain not in domain_nodes:
            domain_nodes[domain] = []
        domain_nodes[domain].append(node)

    for domain, nodes in domain_nodes.items():
        parts = []
        for n in nodes[:5]:
            desc = n.get("description", "")
            conf = n.get("confidence", 0)
            label = n["label"]
            if desc:
                parts.append(f"  - {label}: {desc} (confidence: {conf:.0%})")
            else:
                parts.append(f"  - {label} (confidence: {conf:.0%})")
        context_parts.append(f"{domain.upper()}:\n" + "\n".join(parts))

    # Add connections between relevant nodes
    edges = await get_edges(user_id)
    relevant_set = set(relevant_node_ids)
    relevant_edges = [
        e for e in edges
        if e["source"] in relevant_set and e["target"] in relevant_set
        and e.get("weight", 0) > 0.4
    ][:20]

    if relevant_edges:
        edge_lines = []
        for e in relevant_edges:
            src = node_map.get(e["source"], {}).get("label", e["source"])
            tgt = node_map.get(e["target"], {}).get("label", e["target"])
            edge_lines.append(f"  {src} --[{e['relation']}]--> {tgt} (strength: {e.get('weight',0):.0%})")
        context_parts.append("CONNECTIONS:\n" + "\n".join(edge_lines))

    return "\n\n".join(context_parts) if context_parts else "No specific context found."


async def generate_suggested_questions(user_id: str) -> List[str]:
    """
    Generate contextual suggested questions based on the user's graph.
    Shown when the conversation is empty.
    """
    stats = await get_graph_stats(user_id)
    top_nodes = await get_nodes(user_id)
    top_nodes = sorted(top_nodes, key=lambda n: n.get("confidence", 0), reverse=True)

    wings = [n for n in top_nodes if n.get("type") == "wing"]
    active_domains = [w["label"] for w in wings[:4]]

    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)
    resp = await client.messages.create(
        model=settings.ANTHROPIC_MODEL,
        max_tokens=400,
        messages=[{"role": "user", "content": f"""Generate 5 short, specific, interesting questions 
a person could ask their personal AI about their life.
Their active domains: {', '.join(active_domains)}.
Total brain: {stats['nodes']} nodes.

Make questions feel personal, not generic.
Return ONLY a JSON array of strings. No other text.
Example: ["How am I doing with my savings goal?", ...]"""}]
    )

    try:
        raw = resp.content[0].text.strip().strip("```json").strip("```")
        return json.loads(raw)
    except Exception:
        return [
            "How am I doing financially compared to last quarter?",
            "What patterns keep appearing across my projects?",
            "Who in my network should I reconnect with?",
            "Where is there tension between my goals and reality?",
            "What has changed most in my life over the past 6 months?",
        ]
