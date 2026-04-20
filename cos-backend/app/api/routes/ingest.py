from fastapi import APIRouter, Depends, HTTPException, Body, UploadFile, File
from sqlalchemy.ext.asyncio import AsyncSession
from app.core.database import get_db
from app.utils.auth import get_current_user
from typing import List, Optional
import os, uuid, shutil
from pathlib import Path

# ═══════════════════════════════════════════════════
# INGEST ROUTES  —  /api/ingest
# ═══════════════════════════════════════════════════

from fastapi import APIRouter, UploadFile, File, Depends, HTTPException, BackgroundTasks
from fastapi.responses import StreamingResponse
from sqlalchemy.ext.asyncio import AsyncSession
from typing import List, Optional
import uuid, os, shutil
from pathlib import Path

from app.core.database import get_db
from app.core.config import settings
from app.models.models import SourceFile, IngestionStatus
from app.workers.tasks import ingest_file_task
from app.utils.auth import get_current_user

ingest = APIRouter()

TEMP_DIR = Path("/tmp/cos_uploads")
TEMP_DIR.mkdir(exist_ok=True)


@ingest.post("/upload")
async def upload_file(
    background_tasks: BackgroundTasks,
    file: UploadFile = File(...),
    db: AsyncSession = Depends(get_db),
    user=Depends(get_current_user),
):
    """
    Accept a file, save to R2, immediately return job ID,
    then trigger background ingestion via FastAPI BackgroundTasks.
    User never waits for processing.
    """
    file_id = str(uuid.uuid4())
    filename = file.filename or f"file_{file_id}"
    temp_path = TEMP_DIR / f"{file_id}_{filename}"

    # Save locally first (worker picks it up)
    with open(temp_path, "wb") as f:
        shutil.copyfileobj(file.file, f)

    file_size = temp_path.stat().st_size
    if file_size > settings.MAX_FILE_SIZE_MB * 1024 * 1024:
        temp_path.unlink()
        raise HTTPException(400, f"File too large. Max {settings.MAX_FILE_SIZE_MB}MB.")

    # Create DB record
    source_file = SourceFile(
        id=file_id,
        user_id=str(user.id),
        filename=f"{file_id}_{filename}",
        original_name=filename,
        file_type=Path(filename).suffix.lstrip(".").lower(),
        mime_type=file.content_type,
        size_bytes=file_size,
        status=IngestionStatus.queued.value,
    )
    db.add(source_file)
    await db.commit()

    # Queue background task
    background_tasks.add_task(
        ingest_file_task,
        user_id=str(user.id),
        file_id=file_id,
        file_path=str(temp_path),
        filename=filename,
    )

    return {
        "file_id": file_id,
        "filename": filename,
        "status": "queued",
        "message": "File received. Processing in background.",
    }


@ingest.get("/status/{file_id}")
async def get_ingestion_status(
    file_id: str,
    db: AsyncSession = Depends(get_db),
    user=Depends(get_current_user),
):
    """Poll ingestion status for a file. Frontend polls this every 2s."""
    file_record = await db.get(SourceFile, file_id)
    if not file_record or str(file_record.user_id) != str(user.id):
        raise HTTPException(404, "File not found")

    return {
        "file_id": file_id,
        "status": file_record.status,
        "domain": file_record.domain,
        "fact_count": file_record.fact_count,
        "node_count": file_record.node_count,
        "edge_count": file_record.edge_count,
        "tunnel_count": file_record.tunnel_count,
        "error": file_record.error_message,
        "processed_at": file_record.processed_at,
    }


@ingest.get("/history")
async def get_file_history(
    db: AsyncSession = Depends(get_db),
    user=Depends(get_current_user),
):
    """Get all ingested files for the user."""
    from sqlalchemy import select
    result = await db.execute(
        select(SourceFile)
        .where(SourceFile.user_id == str(user.id))
        .order_by(SourceFile.created_at.desc())
        .limit(100)
    )
    files = result.scalars().all()
    return [
        {
            "id": str(f.id),
            "filename": f.original_name,
            "domain": f.domain,
            "status": f.status,
            "fact_count": f.fact_count,
            "node_count": f.node_count,
            "size_bytes": f.size_bytes,
            "created_at": f.created_at,
        }
        for f in files
    ]

router = ingest
