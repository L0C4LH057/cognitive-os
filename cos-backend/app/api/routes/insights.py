from fastapi import APIRouter, Depends, HTTPException, Body, UploadFile, File
from sqlalchemy.ext.asyncio import AsyncSession
from app.core.database import get_db
from app.utils.auth import get_current_user
from typing import List, Optional
import os, uuid, shutil
from pathlib import Path

# ═══════════════════════════════════════════════════
# INSIGHTS ROUTES  —  /api/insights
# ═══════════════════════════════════════════════════

insights = APIRouter()

from app.models.models import Insight, InsightType
from sqlalchemy import select


@insights.get("/feed")
async def get_insights_feed(
    domain: Optional[str] = None,
    insight_type: Optional[str] = None,
    limit: int = 20,
    offset: int = 0,
    db: AsyncSession = Depends(get_db),
    user=Depends(get_current_user),
):
    """Main home feed — returns insights ordered by recency."""
    query = select(Insight).where(
        Insight.user_id == str(user.id),
        Insight.is_dismissed == False,
    )
    if domain:
        from sqlalchemy import or_
        query = query.where(
            or_(
                Insight.primary_domain == domain,
                Insight.secondary_domain == domain,
            )
        )
    if insight_type:
        query = query.where(Insight.insight_type == insight_type)

    query = query.order_by(Insight.created_at.desc()).offset(offset).limit(limit)
    result = await db.execute(query)
    rows = result.scalars().all()

    return [
        {
            "id": str(i.id),
            "type": i.insight_type,
            "title": i.title,
            "body": i.body,
            "primary_domain": i.primary_domain,
            "secondary_domain": i.secondary_domain,
            "node_ids": i.node_ids,
            "confidence": i.confidence,
            "is_pinned": i.is_pinned,
            "is_new": i.is_new,
            "created_at": i.created_at,
        }
        for i in rows
    ]


@insights.post("/{insight_id}/pin")
async def pin_insight(
    insight_id: str,
    db: AsyncSession = Depends(get_db),
    user=Depends(get_current_user),
):
    insight = await db.get(Insight, insight_id)
    if not insight or str(insight.user_id) != str(user.id):
        raise HTTPException(404)
    insight.is_pinned = not insight.is_pinned
    await db.commit()
    return {"pinned": insight.is_pinned}


@insights.post("/{insight_id}/dismiss")
async def dismiss_insight(
    insight_id: str,
    db: AsyncSession = Depends(get_db),
    user=Depends(get_current_user),
):
    insight = await db.get(Insight, insight_id)
    if not insight or str(insight.user_id) != str(user.id):
        raise HTTPException(404)
    insight.is_dismissed = True
    await db.commit()
    return {"dismissed": True}

router = insights
