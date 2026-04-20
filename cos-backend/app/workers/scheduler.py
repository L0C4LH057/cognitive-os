"""
COS — Background Task Scheduler
Replaces Celery beat for nightly background tasks using APScheduler.
"""

from apscheduler.schedulers.asyncio import AsyncIOScheduler
from apscheduler.triggers.cron import CronTrigger
import logging

from app.workers.tasks import (
    run_decay_for_all_users,
    run_resurface_for_all_users,
    send_weekly_digests,
)

logger = logging.getLogger(__name__)

# Initialize the scheduler
scheduler = AsyncIOScheduler()

def setup_scheduler():
    """Configure and start the background task scheduler."""
    
    # Nightly decay at 2:00 AM
    scheduler.add_job(
        run_decay_for_all_users,
        trigger=CronTrigger(hour=2, minute=0),
        id="nightly_decay",
        name="Nightly knowledge decay pass",
        replace_existing=True,
    )
    
    # Nightly resurface at 3:00 AM
    scheduler.add_job(
        run_resurface_for_all_users,
        trigger=CronTrigger(hour=3, minute=0),
        id="nightly_resurface",
        name="Nightly knowledge resurface pass",
        replace_existing=True,
    )
    
    # Weekly digest on Mondays at 7:00 AM
    scheduler.add_job(
        send_weekly_digests,
        trigger=CronTrigger(day_of_week="mon", hour=7, minute=0),
        id="weekly_digest",
        name="Weekly insights digest",
        replace_existing=True,
    )
    
    scheduler.start()
    logger.info("COS Background Scheduler started.")

def stop_scheduler():
    """Stop the background task scheduler."""
    if scheduler.running:
        scheduler.shutdown()
        logger.info("COS Background Scheduler stopped.")
