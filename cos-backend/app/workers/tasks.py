"""
COS — Background Tasks
Replaces Celery with lightweight async functions.
These run via FastAPI's BackgroundTasks or APScheduler.
"""

import asyncio
from app.core.database import get_db, AsyncSessionLocal

async def ingest_file_task(user_id: str, file_id: str, file_path: str, filename: str):
    """
    Background file ingestion task.
    Triggered immediately after upload completes via BackgroundTasks.
    """
    from app.services.ingestion.pipeline import run_ingestion_pipeline

    async with AsyncSessionLocal() as db:
        try:
            return await run_ingestion_pipeline(
                user_id=user_id,
                file_id=file_id,
                file_path=file_path,
                filename=filename,
                db=db,
            )
        except Exception as e:
            print(f"Error ingesting file {file_id}: {e}")
            raise


async def metabolism_pass_task(user_id: str, pass_type: str):
    """Run a single metabolism pass for one user."""
    from app.services.metabolism.metabolism import run_metabolism_pass

    async with AsyncSessionLocal() as db:
        try:
            return await run_metabolism_pass(user_id, pass_type, db)
        except Exception as e:
            print(f"Error in metabolism pass {pass_type}: {e}")
            raise


async def run_decay_for_all_users():
    """Nightly decay pass for all users."""
    from sqlalchemy import select
    from app.models.models import User
    from app.services.metabolism.metabolism import run_metabolism_pass

    async with AsyncSessionLocal() as db:
        result = await db.execute(select(User.id))
        user_ids = [str(row[0]) for row in result.fetchall()]
        
        for uid in user_ids:
            try:
                await run_metabolism_pass(uid, "decay", db)
            except Exception as e:
                print(f"Decay failed for user {uid}: {e}")


async def run_resurface_for_all_users():
    """Nightly resurface pass for all users."""
    from sqlalchemy import select
    from app.models.models import User
    from app.services.metabolism.metabolism import run_metabolism_pass

    async with AsyncSessionLocal() as db:
        result = await db.execute(select(User.id))
        user_ids = [str(row[0]) for row in result.fetchall()]
        for uid in user_ids:
            try:
                await run_metabolism_pass(uid, "resurface", db)
            except Exception as e:
                print(f"Resurface failed for user {uid}: {e}")


async def send_weekly_digests():
    """Monday morning weekly digest generation for all users."""
    from sqlalchemy import select
    from app.models.models import User
    from app.services.intelligence.insight_engine import generate_weekly_digest

    async with AsyncSessionLocal() as db:
        result = await db.execute(select(User.id, User.email))
        users = result.fetchall()
        for user_id, email in users:
            try:
                digest = await generate_weekly_digest(str(user_id))
                print(f"Digest for {email or user_id}: {digest.get('summary', 'Generated')}")
            except Exception as e:
                print(f"Digest failed for {email or user_id}: {e}")
