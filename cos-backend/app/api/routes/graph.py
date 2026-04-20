from fastapi import APIRouter, Depends, HTTPException, Body, UploadFile, File
from sqlalchemy.ext.asyncio import AsyncSession
from app.core.database import get_db
from app.utils.auth import get_current_user
from typing import List, Optional
import os, uuid, shutil
from pathlib import Path

# ═══════════════════════════════════════════════════
# GRAPH ROUTES  —  /api/graph
# ═══════════════════════════════════════════════════

graph = APIRouter()

from app.core.graph_db import (
    get_nodes, get_edges, get_graph_stats, compute_coherence,
    compute_spreading_activation, discover_tunnels
)


@graph.get("/full")
async def get_full_graph(
    domain: Optional[str] = None,
    born_before: Optional[str] = None,
    user=Depends(get_current_user),
):
    """
    Return full graph data for visualization.
    Optionally filter by domain or time (for timeline scrubber).
    """
    nodes = await get_nodes(str(user.id), domain=domain, born_before=born_before)
    edges = await get_edges(str(user.id), born_before=born_before)
    stats = await get_graph_stats(str(user.id))

    return {
        "nodes": nodes,
        "edges": edges,
        "stats": stats,
    }


@graph.get("/stats")
async def get_stats(user=Depends(get_current_user)):
    """Quick stats for the brain stats bar in the UI."""
    stats = await get_graph_stats(str(user.id))
    coherence = await compute_coherence(str(user.id))
    return {**stats, **coherence}


@graph.get("/node/{node_id}/neighborhood")
async def get_node_neighborhood(
    node_id: str,
    user=Depends(get_current_user),
):
    """Get a node and all its direct connections. Used when clicking a node."""
    activation = await compute_spreading_activation(
        str(user.id), [node_id], max_depth=1
    )
    neighbor_ids = list(activation.keys())
    nodes = await get_nodes(str(user.id))
    node_map = {n["id"]: n for n in nodes}
    neighborhood_nodes = [node_map[nid] for nid in neighbor_ids if nid in node_map]

    edges = await get_edges(str(user.id), node_id=node_id)

    return {
        "center_node": node_map.get(node_id),
        "neighbors": neighborhood_nodes,
        "edges": edges,
    }


@graph.get("/tunnels")
async def get_tunnels(user=Depends(get_current_user)):
    """Return all discovered tunnels."""
    return await discover_tunnels(str(user.id))


@graph.get("/timeline")
async def get_timeline_frames(user=Depends(get_current_user)):
    """
    Return graph snapshots for each month, for the timeline animation.
    """
    from sqlalchemy import select, func as sqlfunc
    nodes = await get_nodes(str(user.id))

    # Group node appearances by month
    from collections import defaultdict
    from datetime import datetime

    monthly: dict = defaultdict(list)
    for node in nodes:
        born = node.get("born_at", "")
        if born:
            try:
                dt = datetime.fromisoformat(born.replace("Z", "+00:00"))
                key = dt.strftime("%Y-%m")
                monthly[key].append(node["id"])
            except Exception:
                pass

    frames = []
    cumulative = []
    for month in sorted(monthly.keys()):
        cumulative.extend(monthly[month])
        frames.append({
            "month": month,
            "new_node_ids": monthly[month],
            "total_node_count": len(cumulative),
            "cumulative_node_ids": list(cumulative),
        })

    return {"frames": frames}

router = graph
