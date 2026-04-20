from fastapi import APIRouter, Depends, HTTPException, Body, UploadFile, File, BackgroundTasks
from sqlalchemy.ext.asyncio import AsyncSession
from app.core.database import get_db
from app.utils.auth import get_current_user
from typing import List, Optional
import os, uuid, shutil
from pathlib import Path

# ═══════════════════════════════════════════════════
# METABOLISM ROUTES  —  /api/metabolism
# ═══════════════════════════════════════════════════

from app.workers.tasks import metabolism_pass_task
from app.core.graph_db import compute_coherence

metabolism = APIRouter()


@metabolism.post("/run/{pass_type}")
async def trigger_metabolism(
    pass_type: str,
    background_tasks: BackgroundTasks,
    user=Depends(get_current_user),
):
    """Manually trigger a metabolism pass. Returns job ID."""
    valid = ["lint", "resurface", "red_team", "horizon", "decay"]
    if pass_type not in valid:
        raise HTTPException(400, f"Invalid pass type. Choose from: {valid}")

    background_tasks.add_task(metabolism_pass_task, str(user.id), pass_type)
    return {"status": "queued", "pass_type": pass_type}


@metabolism.get("/coherence")
async def get_coherence(user=Depends(get_current_user)):
    """Get current graph coherence metrics."""
    return await compute_coherence(str(user.id))

router = metabolism
