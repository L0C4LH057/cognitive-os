from fastapi import APIRouter, Depends, HTTPException, Body, UploadFile, File
from fastapi.responses import StreamingResponse
from sqlalchemy.ext.asyncio import AsyncSession
from app.core.database import get_db
from app.utils.auth import get_current_user
from typing import List, Optional
import os, uuid, shutil
from pathlib import Path

# ═══════════════════════════════════════════════════
# CONVERSATION ROUTES  —  /api/conversation
# ═══════════════════════════════════════════════════

from fastapi import Body
from app.services.intelligence.conversation import (
    run_conversation, generate_suggested_questions
)
from app.models.models import ConversationSession, ConversationMessage

conversation = APIRouter()


@conversation.post("/message")
async def send_message(
    message: str = Body(...),
    session_id: Optional[str] = Body(None),
    history: Optional[List[dict]] = Body(None),
    db: AsyncSession = Depends(get_db),
    user=Depends(get_current_user),
):
    """Stream a COS response to a user message."""
    async def generate():
        async for chunk in run_conversation(
            user_id=str(user.id),
            message=message,
            session_id=session_id,
            history=history or [],
            stream=True,
        ):
            yield chunk

    return StreamingResponse(generate(), media_type="text/plain")


@conversation.get("/suggestions")
async def get_suggestions(user=Depends(get_current_user)):
    """Get contextual suggested questions for the empty conversation state."""
    return await generate_suggested_questions(str(user.id))

router = conversation
