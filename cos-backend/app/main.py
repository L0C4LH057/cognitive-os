"""
COS — Cognitive Operating System
FastAPI Backend — Main Application Entry Point
"""

from contextlib import asynccontextmanager
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from fastapi.middleware.gzip import GZipMiddleware

from app.core.config import settings
from app.core.database import init_db
from app.core.graph_db import init_graph_db
from app.api.routes import (
    auth, ingest, graph, insights,
    conversation, domains, metabolism, mcp
)


@asynccontextmanager
async def lifespan(app: FastAPI):
    from app.workers.scheduler import setup_scheduler, stop_scheduler
    from app.core.llm import llm
    # Startup
    await init_db()
    await init_graph_db()
    llm.initialize(settings)
    setup_scheduler()
    print("COS backend online.")
    yield
    # Shutdown
    stop_scheduler()
    print("COS backend shutting down.")


app = FastAPI(
    title="COS — Cognitive Operating System API",
    description="Personal intelligence engine. Your life, compiled.",
    version="1.0.0",
    lifespan=lifespan,
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=settings.ALLOWED_ORIGINS,
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)
app.add_middleware(GZipMiddleware, minimum_size=1000)

# Route registration
app.include_router(auth.router,         prefix="/api/auth",         tags=["auth"])
app.include_router(ingest.router,       prefix="/api/ingest",       tags=["ingestion"])
app.include_router(graph.router,        prefix="/api/graph",        tags=["graph"])
app.include_router(insights.router,     prefix="/api/insights",     tags=["insights"])
app.include_router(conversation.router, prefix="/api/conversation",  tags=["conversation"])
app.include_router(domains.router,      prefix="/api/domains",      tags=["domains"])
app.include_router(metabolism.router,   prefix="/api/metabolism",   tags=["metabolism"])
app.include_router(mcp.router,          prefix="/api/mcp",          tags=["mcp"])


@app.get("/health")
async def health():
    return {"status": "alive", "system": "COS"}
