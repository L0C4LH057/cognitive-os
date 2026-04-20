from fastapi import APIRouter, Depends, HTTPException, Body, UploadFile, File
from sqlalchemy.ext.asyncio import AsyncSession
from app.core.database import get_db
from app.utils.auth import get_current_user
from typing import List, Optional
import os, uuid, shutil
from pathlib import Path

from app.core.graph_db import get_graph_stats, compute_coherence

mcp = APIRouter()


@mcp.get("/tools")
async def list_mcp_tools(user=Depends(get_current_user)):
    """MCP tool discovery endpoint."""
    return {
        "tools": [
            {
                "name": "query_knowledge_graph",
                "description": "Query the user's personal knowledge graph with a natural language question",
                "parameters": {"query": "string", "max_nodes": "integer (optional)"},
            },
            {
                "name": "get_domain_nodes",
                "description": "Get all nodes for a specific life domain",
                "parameters": {"domain": "goals|finance|projects|people|personal|knowledge"},
            },
            {
                "name": "find_connections",
                "description": "Find connections between two concepts in the graph",
                "parameters": {"concept_a": "string", "concept_b": "string"},
            },
            {
                "name": "get_graph_stats",
                "description": "Get current brain statistics",
                "parameters": {},
            },
        ]
    }


@mcp.post("/tools/query_knowledge_graph")
async def mcp_query_graph(
    query: str = Body(...),
    max_nodes: int = Body(10),
    user=Depends(get_current_user),
):
    """MCP tool: query the knowledge graph."""
    from app.services.intelligence.conversation import _find_relevant_nodes, _build_graph_context
    node_ids = await _find_relevant_nodes(str(user.id), query)
    context = await _build_graph_context(str(user.id), node_ids[:max_nodes], query)
    return {"context": context, "node_ids": node_ids[:max_nodes]}


@mcp.post("/tools/get_graph_stats")
async def mcp_graph_stats(user=Depends(get_current_user)):
    """MCP tool: get brain statistics."""
    stats = await get_graph_stats(str(user.id))
    coherence = await compute_coherence(str(user.id))
    return {**stats, **coherence}

router = mcp
