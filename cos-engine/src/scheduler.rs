use std::sync::Arc;
use std::time::Duration;

use crate::db::repo;
use crate::metabolism;
use crate::state::AppState;

/// Lightweight in-process background metabolism scheduler (replaces Celery + Redis + APScheduler!).
/// Runs periodic decay, resurface, and lint passes across all users without blocking requests.
pub fn spawn_scheduler(state: Arc<AppState>) {
    tokio::spawn(async move {
        // Check every 6 hours
        let mut ticker = tokio::time::interval(Duration::from_secs(6 * 60 * 60));
        // Skip the immediate first tick so startup stays instant
        ticker.tick().await;

        loop {
            ticker.tick().await;
            let user_ids = repo::list_all_user_ids(&state.db).unwrap_or_default();
            for uid in user_ids {
                for pass in ["decay", "lint", "resurface"] {
                    match metabolism::run_pass(&state, &uid, pass).await {
                        Ok(res) => tracing::info!(
                            user_id = %uid,
                            pass = pass,
                            updated = res.facts_updated,
                            issues = res.issues_found,
                            "scheduled metabolism pass complete"
                        ),
                        Err(e) => tracing::warn!(user_id = %uid, pass = pass, error = %e, "scheduled metabolism failed"),
                    }
                }
            }
        }
    });
}
