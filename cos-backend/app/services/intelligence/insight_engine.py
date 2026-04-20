"""
COS — Insight Generation Engine
Produces meaningful, human-readable insights from the knowledge graph.

Insight types:
  Connection  — two things are linked that the user hasn't noticed
  Evolution   — something has changed significantly over time
  Pattern     — the same thing keeps recurring across domains
  Tension     — two things are pulling in opposite directions
  Momentum    — something is gaining or losing energy
"""

import json
import asyncio
from typing import List, Dict, Any, Optional
from datetime import datetime, timedelta
import anthropic

from app.core.config import settings
from app.core.graph_db import (
    get_nodes, get_edges, compute_spreading_activation,
    discover_tunnels, get_graph_stats
)
from app.models.models import Insight, InsightType, DomainEnum


# ─────────────────────────────────────────────
# ENTRY POINT
# ─────────────────────────────────────────────

async def queue_insight_generation(
    user_id: str,
    new_node_ids: List[str],
    domain: DomainEnum,
):
    """Called after ingestion. Generates insights for newly added nodes."""
    try:
        await generate_insights_for_nodes(user_id, new_node_ids, domain)
    except Exception as e:
        print(f"Insight generation failed for user {user_id}: {e}")


async def generate_insights_for_nodes(
    user_id: str,
    node_ids: List[str],
    domain: DomainEnum,
    db=None,
) -> List[Dict]:
    """
    Main insight generation flow:
    1. Spreading activation from new nodes
    2. Check for cross-domain connections (tunnels)
    3. Check for evolution (time-based changes)
    4. Check for patterns (recurring entities)
    5. Check for tensions (conflicting facts)
    6. Generate human language insight via Claude
    """
    insights = []

    # Activate the graph from new nodes
    activation = await compute_spreading_activation(user_id, node_ids, max_depth=3)
    activated_nodes = list(activation.keys())

    # Load node details for activated neighborhood
    all_nodes = await get_nodes(user_id)
    node_map = {n["id"]: n for n in all_nodes}
    activated_node_objects = [node_map[nid] for nid in activated_nodes if nid in node_map]

    # ── Check 1: Cross-domain connection insights
    cross_domain = _find_cross_domain_pairs(activated_node_objects, domain.value)
    for pair in cross_domain[:3]:
        insight = await _generate_connection_insight(user_id, pair, node_map)
        if insight:
            insights.append(insight)

    # ── Check 2: Tunnel-based insights (high MI connections)
    tunnels = await discover_tunnels(user_id)
    for tunnel in tunnels[:2]:
        insight = await _generate_tunnel_insight(user_id, tunnel)
        if insight:
            insights.append(insight)

    # ── Check 3: Pattern detection
    pattern = await _detect_patterns(user_id, activated_node_objects)
    if pattern:
        insights.append(pattern)

    # ── Check 4: Tension detection
    tension = await _detect_tensions(user_id, node_ids, node_map)
    if tension:
        insights.append(tension)

    return insights


# ─────────────────────────────────────────────
# INSIGHT GENERATORS
# ─────────────────────────────────────────────

async def _generate_connection_insight(
    user_id: str,
    pair: Dict,
    node_map: Dict,
) -> Optional[Dict]:
    """Generate a Connection insight between two cross-domain nodes."""
    node_a = node_map.get(pair["node_a_id"])
    node_b = node_map.get(pair["node_b_id"])
    if not node_a or not node_b:
        return None

    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)

    prompt = f"""You are COS, a personal intelligence system.
Write ONE short, warm, human insight (2-3 sentences max) connecting these 
two things from the user's life. Sound like a wise advisor who noticed 
something interesting. Be specific, not generic.

Thing A: "{node_a['label']}" (from their {node_a['domain']} domain)
Description A: {node_a.get('description', '')}

Thing B: "{node_b['label']}" (from their {node_b['domain']} domain)  
Description B: {node_b.get('description', '')}

Write only the insight text. No headers, no labels."""

    resp = await client.messages.create(
        model=settings.ANTHROPIC_MODEL,
        max_tokens=200,
        messages=[{"role": "user", "content": prompt}]
    )

    body = resp.content[0].text.strip()
    if len(body) < 20:
        return None

    return {
        "insight_type": InsightType.connection,
        "title": f"{node_a['label']} connects to {node_b['label']}",
        "body": body,
        "primary_domain": node_a["domain"],
        "secondary_domain": node_b["domain"],
        "node_ids": [node_a["id"], node_b["id"]],
        "confidence": pair.get("weight", 0.65),
    }


async def _generate_tunnel_insight(
    user_id: str,
    tunnel: Dict,
) -> Optional[Dict]:
    """Generate an insight specifically for a newly discovered tunnel."""
    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)

    prompt = f"""You are COS, a personal intelligence system.
A cross-domain connection (called a "tunnel") was just discovered in 
this person's life. Write ONE short, exciting insight (2-3 sentences) 
that reveals why this connection matters. Start with what was discovered.

Connection: "{tunnel['source_label']}" ({tunnel['source_domain']}) 
            is deeply connected to 
            "{tunnel['target_label']}" ({tunnel['target_domain']})
Strength: {tunnel['mutual_information']:.0%} connection strength
Shared sources: {tunnel['shared_sources']} documents mention both

Sound warm and insightful, not technical. Write only the insight text."""

    resp = await client.messages.create(
        model=settings.ANTHROPIC_MODEL,
        max_tokens=200,
        messages=[{"role": "user", "content": prompt}]
    )

    body = resp.content[0].text.strip()
    return {
        "insight_type": InsightType.connection,
        "title": f"New tunnel: {tunnel['source_label']} ↔ {tunnel['target_label']}",
        "body": body,
        "primary_domain": tunnel["source_domain"],
        "secondary_domain": tunnel["target_domain"],
        "node_ids": [tunnel["source_id"], tunnel["target_id"]],
        "confidence": tunnel["mutual_information"],
        "is_tunnel": True,
    }


async def _detect_patterns(
    user_id: str, nodes: List[Dict]
) -> Optional[Dict]:
    """
    Detect recurring themes — labels or concepts that appear
    across multiple domains. Indicates a core pattern in the user's life.
    """
    label_domains: Dict[str, List[str]] = {}
    for node in nodes:
        key = node["label"].lower()
        if key not in label_domains:
            label_domains[key] = []
        label_domains[key].append(node["domain"])

    # Find labels appearing in 3+ domains
    cross_domain_labels = {
        label: domains for label, domains in label_domains.items()
        if len(set(domains)) >= 3 and len(label) > 3
    }

    if not cross_domain_labels:
        return None

    label, domains = next(iter(cross_domain_labels.items()))
    domain_list = list(set(domains))

    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)
    resp = await client.messages.create(
        model=settings.ANTHROPIC_MODEL,
        max_tokens=200,
        messages=[{"role": "user", "content": f"""You are COS.
Write one short insight (2-3 sentences) about this life pattern:
The concept "{label}" appears across {len(domain_list)} domains: {', '.join(domain_list)}.
What does this pattern reveal about this person? Be specific and warm."""}]
    )

    return {
        "insight_type": InsightType.pattern,
        "title": f"Pattern: '{label}' appears across {len(domain_list)} domains",
        "body": resp.content[0].text.strip(),
        "primary_domain": domain_list[0],
        "node_ids": [n["id"] for n in nodes if n["label"].lower() == label],
        "confidence": 0.72,
    }


async def _detect_tensions(
    user_id: str,
    node_ids: List[str],
    node_map: Dict,
) -> Optional[Dict]:
    """
    Detect tensions — cases where goals or values conflict with
    actual behavior reflected in other domains.
    """
    goal_nodes = [n for n in node_map.values()
                  if n.get("domain") == "goals" and n["id"] in node_ids]
    finance_nodes = [n for n in node_map.values()
                     if n.get("domain") == "finance" and n["id"] in node_ids]

    if not goal_nodes or not finance_nodes:
        return None

    goal = goal_nodes[0]
    finance = finance_nodes[0]

    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)
    resp = await client.messages.create(
        model=settings.ANTHROPIC_MODEL,
        max_tokens=200,
        messages=[{"role": "user", "content": f"""You are COS.
Identify if there's a potential tension between these two aspects of 
someone's life, and write ONE short insight (2-3 sentences) if there is.
If there's no real tension, say "No tension detected" and nothing else.

Goal: "{goal['label']}" — {goal.get('description', '')}
Finance reality: "{finance['label']}" — {finance.get('description', '')}

Be specific, warm, non-judgmental."""}]
    )

    body = resp.content[0].text.strip()
    if "No tension detected" in body:
        return None

    return {
        "insight_type": InsightType.tension,
        "title": f"Tension: {goal['label']} vs {finance['label']}",
        "body": body,
        "primary_domain": "goals",
        "secondary_domain": "finance",
        "node_ids": [goal["id"], finance["id"]],
        "confidence": 0.60,
    }


# ─────────────────────────────────────────────
# WEEKLY DIGEST
# ─────────────────────────────────────────────

async def generate_weekly_digest(user_id: str) -> Dict[str, Any]:
    """
    Generate the weekly digest for the home screen banner.
    Called by the Celery weekly scheduler.
    """
    stats = await get_graph_stats(user_id)
    all_nodes = await get_nodes(user_id)

    # Nodes added in last 7 days
    week_ago = (datetime.utcnow() - timedelta(days=7)).isoformat()
    new_nodes = [n for n in all_nodes if n.get("born_at", "") >= week_ago]
    new_domains = list(set(n["domain"] for n in new_nodes))

    tunnels = await discover_tunnels(user_id)
    new_tunnels = len(tunnels)

    client = anthropic.AsyncAnthropic(api_key=settings.ANTHROPIC_API_KEY)
    resp = await client.messages.create(
        model=settings.ANTHROPIC_MODEL,
        max_tokens=150,
        messages=[{"role": "user", "content": f"""You are COS.
Write a warm, one-sentence weekly summary for the user's brain dashboard.
Keep it under 20 words. Be specific.

This week: {len(new_nodes)} new facts added, touching {', '.join(new_domains) or 'no'} domains.
{new_tunnels} new cross-domain connections discovered.
Total brain: {stats['nodes']} nodes, {stats['edges']} connections.

Write only the summary sentence."""}]
    )

    return {
        "summary": resp.content[0].text.strip(),
        "new_nodes": len(new_nodes),
        "new_tunnels": new_tunnels,
        "domains_active": new_domains,
        "total_nodes": stats["nodes"],
        "total_connections": stats["edges"],
        "total_tunnels": stats["tunnels"],
    }


# ─────────────────────────────────────────────
# AAAK WAKE-UP PROMPT BUILDER
# ─────────────────────────────────────────────

async def build_aaak_prompt(user_id: str, focus_domains: List[str] = None) -> str:
    """
    Build the AAAK (Agentic Shorthand) wake-up prompt.
    This is the ultra-compressed context loaded at the start of
    every conversation. Target: ~120-200 tokens.

    Format: [WHO] [TOP NODES PER DOMAIN] [ACTIVE PROJECTS] [RECENT]
    """
    all_nodes = await get_nodes(user_id)
    stats = await get_graph_stats(user_id)

    # Filter to high-confidence wing + top room nodes
    wings = [n for n in all_nodes if n.get("type") == "wing"]
    top_rooms = sorted(
        [n for n in all_nodes if n.get("type") == "room"],
        key=lambda x: x.get("confidence", 0),
        reverse=True
    )[:12]

    domain_summaries = {}
    for room in top_rooms:
        d = room.get("domain", "misc")
        if d not in domain_summaries:
            domain_summaries[d] = []
        domain_summaries[d].append(room["label"])

    lines = [f"BRAIN[{stats['nodes']}n,{stats['edges']}e,{stats['tunnels']}t]"]
    for domain, labels in domain_summaries.items():
        lines.append(f"{domain.upper()[:3]}:{','.join(labels[:4])}")

    return " | ".join(lines)


# ─────────────────────────────────────────────
# HELPERS
# ─────────────────────────────────────────────

def _find_cross_domain_pairs(nodes: List[Dict], source_domain: str) -> List[Dict]:
    """Find node pairs from different domains in the activated set."""
    pairs = []
    source_nodes = [n for n in nodes if n.get("domain") == source_domain]
    other_nodes = [n for n in nodes if n.get("domain") != source_domain
                   and n.get("domain") != "tunnel"]

    for sn in source_nodes[:5]:
        for on in other_nodes[:5]:
            pairs.append({
                "node_a_id": sn["id"],
                "node_b_id": on["id"],
                "weight": 0.65,
            })

    return pairs[:5]
