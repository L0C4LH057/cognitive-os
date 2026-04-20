"""
COS — Knowledge Metabolism Service
Background passes that keep the knowledge graph healthy,
accurate, and coherent over time.

Passes:
  Lint     — find contradictions and integrity issues
  Resurface — identify stale facts needing re-validation
  Red-team — challenge high-confidence claims
  Horizon  — find missing links and knowledge gaps
  Decay    — reduce confidence of unused/old nodes
"""

import asyncio
from datetime import datetime, timedelta
from typing import List, Dict, Any, Optional
import anthropic
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy import select, update

from app.core.config import settings
from app.core.graph_db import (
    get_nodes, get_edges, compute_coherence, get_graph_stats
)
from app.models.models import ExtractedFact, MetabolismLog, IngestionStatus


# ─────────────────────────────────────────────
# METABOLISM ORCHESTRATOR
# ─────────────────────────────────────────────

async def run_metabolism_pass(
    user_id: str,
    pass_type: str,   # lint | resurface | red_team | horizon | decay
    db: AsyncSession,
) -> Dict[str, Any]:
    """
    Run a single metabolism pass. Called by Celery beat scheduler
    or manually triggered by user from settings.
    """
    started = datetime.utcnow()
    kappa_before = (await compute_coherence(user_id))["kappa"]

    result = {}
    if pass_type == "lint":
        result = await _lint_pass(user_id, db)
    elif pass_type == "resurface":
        result = await _resurface_pass(user_id, db)
    elif pass_type == "red_team":
        result = await _red_team_pass(user_id, db)
    elif pass_type == "horizon":
        result = await _horizon_pass(user_id)
    elif pass_type == "decay":
        result = await _decay_pass(user_id, db)
    else:
        raise ValueError(f"Unknown pass type: {pass_type}")

    kappa_after = (await compute_coherence(user_id))["kappa"]
    duration_ms = int((datetime.utcnow() - started).total_seconds() * 1000)

    # Log the pass
    log = MetabolismLog(
        user_id=user_id,
        pass_type=pass_type,
        nodes_checked=result.get("nodes_checked", 0),
        facts_updated=result.get("facts_updated", 0),
        issues_found=result.get("issues_found", 0),
        tunnels_found=result.get("tunnels_found", 0),
        kappa_before=kappa_before,
        kappa_after=kappa_after,
        duration_ms=duration_ms,
        summary=result,
    )
    db.add(log)
    await db.commit()

    return {
        "pass_type": pass_type,
        "kappa_before": kappa_before,
        "kappa_after": kappa_after,
        "delta_kappa": round(kappa_after - kappa_before, 4),
        "duration_ms": duration_ms,
        **result,
    }


# ─────────────────────────────────────────────
# LINT PASS — Find contradictions
# ─────────────────────────────────────────────

async def _lint_pass(user_id: str, db: AsyncSession) -> Dict:
    """
    Check for contradictions in the graph.
    Examples: two different values for the same attribute,
    temporal inconsistencies, orphaned nodes.
    """
    issues = []
    facts_updated = 0

    # Find facts with same head+relation but different tails
    result = await db.execute(
        select(ExtractedFact)
        .where(
            ExtractedFact.user_id == user_id,
            ExtractedFact.is_stale == False,
        )
        .order_by(ExtractedFact.head_entity, ExtractedFact.relation)
    )
    all_facts = result.scalars().all()

    # Group by head+relation
    groups: Dict[str, List] = {}
    for fact in all_facts:
        key = f"{fact.head_entity.lower()}|{fact.relation}"
        if key not in groups:
            groups[key] = []
        groups[key].append(fact)

    for key, group in groups.items():
        if len(group) > 1:
            # Multiple values — check if they conflict
            tails = [f.tail_entity for f in group]
            unique_tails = set(t.lower() for t in tails)
            if len(unique_tails) > 1:
                # Potential contradiction — keep highest confidence, flag others
                sorted_group = sorted(group, key=lambda f: f.confidence, reverse=True)
                winner = sorted_group[0]
                for loser in sorted_group[1:]:
                    loser.confidence = loser.confidence * 0.7  # reduce confidence
                    loser.is_stale = True
                    facts_updated += 1
                issues.append({
                    "type": "contradiction",
                    "key": key,
                    "values": list(unique_tails),
                    "kept": winner.tail_entity,
                })

    await db.flush()

    return {
        "nodes_checked": len(all_facts),
        "facts_updated": facts_updated,
        "issues_found": len(issues),
        "issues": issues[:10],
    }


# ─────────────────────────────────────────────
# RESURFACE PASS — Flag stale facts
# ─────────────────────────────────────────────

async def _resurface_pass(user_id: str, db: AsyncSession) -> Dict:
    """
    Find facts that haven't been verified recently.
    Marks them for re-validation and surfaces them to the user
    as "check this" insights.
    Dynamic facts (salaries, project statuses) decay faster.
    """
    cutoff_date = datetime.utcnow() - timedelta(
        days=int(1 / settings.CONFIDENCE_DECAY_RATE)
    )

    result = await db.execute(
        select(ExtractedFact).where(
            ExtractedFact.user_id == user_id,
            ExtractedFact.last_verified < cutoff_date,
            ExtractedFact.is_atemporal == False,
            ExtractedFact.is_stale == False,
            ExtractedFact.confidence > 0.5,
        ).limit(50)
    )
    stale_facts = result.scalars().all()

    resurfaced = []
    for fact in stale_facts:
        days_old = (datetime.utcnow() - fact.last_verified).days
        decay = fact.decay_rate * days_old
        fact.confidence = max(0.1, fact.confidence - decay)
        if fact.confidence < 0.3:
            fact.is_stale = True
        resurfaced.append({
            "head": fact.head_entity,
            "relation": fact.relation,
            "tail": fact.tail_entity,
            "days_since_verified": days_old,
            "new_confidence": round(fact.confidence, 2),
        })

    await db.flush()

    return {
        "nodes_checked": len(stale_facts),
        "facts_updated": len(stale_facts),
        "issues_found": len([f for f in stale_facts if f.is_stale]),
        "resurfaced": resurfaced[:10],
    }


# ─────────────────────────────────────────────
# RED-TEAM PASS — Challenge high-confidence claims
# ─────────────────────────────────────────────

async def _red_team_pass(user_id: str, db: AsyncSession) -> Dict:
    """
    Use Claude to challenge the system's most confident claims.
    Identifies potential errors or overconfident assertions.
    """
    result = await db.execute(
        select(ExtractedFact).where(
            ExtractedFact.user_id == user_id,
            ExtractedFact.confidence >= 0.85,
            ExtractedFact.is_stale == False,
        ).order_by(ExtractedFact.confidence.desc()).limit(20)
    )
    high_conf_facts = result.scalars().all()

    if not high_conf_facts:
        return {"nodes_checked": 0, "facts_updated": 0, "issues_found": 0}

    facts_text = "\n".join([
        f"- {f.head_entity} {f.relation} {f.tail_entity} (confidence: {f.confidence:.0%})"
        for f in high_conf_facts
    ])

    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)
    resp = await client.messages.create(
        model=settings.ANTHROPIC_MODEL,
        max_tokens=800,
        messages=[{"role": "user", "content": f"""You are auditing a personal knowledge graph.
These are the system's most confident claims about a person's life.
Identify any that seem:
1. Potentially outdated (things that change over time)
2. Overly specific without enough context
3. Potentially incorrect if taken out of context

Facts:
{facts_text}

Return ONLY a JSON array of issues:
[{{"fact_index": 0, "issue": "description", "severity": "low|medium|high"}}]
Return empty array [] if no issues found."""}]
    )

    import json, re
    issues = []
    facts_updated = 0
    try:
        raw = resp.content[0].text.strip().strip("```json").strip("```")
        issues = json.loads(raw)
        for issue in issues:
            idx = issue.get("fact_index", -1)
            if 0 <= idx < len(high_conf_facts):
                fact = high_conf_facts[idx]
                severity = issue.get("severity", "low")
                reduction = {"low": 0.05, "medium": 0.15, "high": 0.25}.get(severity, 0.05)
                fact.confidence = max(0.2, fact.confidence - reduction)
                facts_updated += 1
    except Exception:
        pass

    await db.flush()
    return {
        "nodes_checked": len(high_conf_facts),
        "facts_updated": facts_updated,
        "issues_found": len(issues),
    }


# ─────────────────────────────────────────────
# HORIZON PASS — Find missing links
# ─────────────────────────────────────────────

async def _horizon_pass(user_id: str) -> Dict:
    """
    Explore frontier topics — identify gaps in the knowledge graph
    where important connections might be missing.
    Returns suggestions for what the user could add next.
    """
    all_nodes = await get_nodes(user_id)
    stats = await get_graph_stats(user_id)

    # Find domains with very few nodes (gaps)
    domain_counts: Dict[str, int] = {}
    for node in all_nodes:
        d = node.get("domain", "misc")
        domain_counts[d] = domain_counts.get(d, 0) + 1

    all_domains = ["goals", "finance", "projects", "people", "personal", "knowledge"]
    sparse_domains = [d for d in all_domains if domain_counts.get(d, 0) < 3]

    # Find high-degree nodes with no cross-domain connections
    wing_nodes = [n for n in all_nodes if n.get("type") == "wing"]
    all_edges = await get_edges(user_id)
    node_edge_count = {}
    for e in all_edges:
        node_edge_count[e["source"]] = node_edge_count.get(e["source"], 0) + 1
        node_edge_count[e["target"]] = node_edge_count.get(e["target"], 0) + 1

    isolated_wings = [n for n in wing_nodes if node_edge_count.get(n["id"], 0) < 2]

    suggestions = []
    for domain in sparse_domains:
        suggestions.append({
            "type": "gap",
            "domain": domain,
            "message": f"Your {domain} domain has very little data. Adding documents here would grow your brain.",
        })
    for node in isolated_wings[:2]:
        suggestions.append({
            "type": "isolated",
            "node": node["label"],
            "domain": node["domain"],
            "message": f"Your {node['label']} wing has few connections. It may not be fully represented yet.",
        })

    return {
        "nodes_checked": len(all_nodes),
        "facts_updated": 0,
        "issues_found": len(suggestions),
        "suggestions": suggestions,
        "sparse_domains": sparse_domains,
    }


# ─────────────────────────────────────────────
# DECAY PASS — Reduce unused node importance
# ─────────────────────────────────────────────

async def _decay_pass(user_id: str, db: AsyncSession) -> Dict:
    """
    Apply confidence decay to facts and nodes that haven't been
    accessed or reinforced recently.
    Simulates cognitive forgetting — what you don't use, you lose.
    """
    cutoff = datetime.utcnow() - timedelta(days=30)
    facts_updated = 0

    result = await db.execute(
        select(ExtractedFact).where(
            ExtractedFact.user_id == user_id,
            ExtractedFact.last_verified < cutoff,
            ExtractedFact.is_atemporal == False,
            ExtractedFact.is_stale == False,
        ).limit(200)
    )
    old_facts = result.scalars().all()

    for fact in old_facts:
        days_old = max(0, (datetime.utcnow() - fact.last_verified).days - 30)
        decay_amount = settings.CONFIDENCE_DECAY_RATE * days_old * 0.1
        fact.confidence = max(0.05, fact.confidence - decay_amount)
        if fact.confidence < 0.15:
            fact.is_stale = True
        facts_updated += 1

    await db.flush()

    return {
        "nodes_checked": len(old_facts),
        "facts_updated": facts_updated,
        "issues_found": len([f for f in old_facts if f.is_stale]),
    }
