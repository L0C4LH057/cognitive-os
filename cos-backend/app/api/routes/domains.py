from fastapi import APIRouter, Depends, HTTPException, Body, UploadFile, File
from sqlalchemy.ext.asyncio import AsyncSession
from app.core.database import get_db
from app.utils.auth import get_current_user
from typing import List, Optional
import os, uuid, shutil
from pathlib import Path

from app.core.graph_db import get_nodes, get_edges

domains = APIRouter()


@domains.get("/{domain_name}/summary")
async def get_domain_summary(
    domain_name: str,
    user=Depends(get_current_user),
):
    """Get a domain deep-dive: summary, rooms, cross-connections."""
    nodes = await get_nodes(str(user.id), domain=domain_name)
    edges = await get_edges(str(user.id))

    # Cross-domain edges from this domain
    node_ids = {n["id"] for n in nodes}
    cross_edges = [
        e for e in edges
        if (e["source"] in node_ids) != (e["target"] in node_ids)
    ]

    return {
        "domain": domain_name,
        "node_count": len(nodes),
        "nodes": nodes,
        "cross_domain_connections": cross_edges[:20],
    }

router = domains
