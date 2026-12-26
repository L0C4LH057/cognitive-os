mod api;
mod auth;
mod config;
mod db;
mod error;
mod graph;
mod ingestion;
mod intelligence;
mod metabolism;
mod scheduler;
mod state;

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use crate::config::Config;
use crate::db::{repo, Database};
use crate::graph::GraphEngine;
use crate::intelligence::llm::LLMRouter;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "cos_engine=info,tower_http=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = Config::from_env();
    std::fs::create_dir_all(&cfg.uploads_dir)?;

    let db = Database::open(&cfg.db_path)?;
    if cfg.dev_mode {
        let _ = repo::ensure_user(&db, &cfg.dev_user_id, "dev@cos.local");
    }

    let graph = GraphEngine::hydrate(db.clone())?;
    let llm = LLMRouter::from_config(&cfg);

    let state = Arc::new(AppState {
        config: cfg.clone(),
        db,
        graph,
        llm,
    });

    if cfg.enable_scheduler {
        scheduler::spawn_scheduler(state.clone());
    }

    let app = api::build_router(state);
    let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port).parse()?;
    tracing::info!(
        %addr,
        dev_mode = cfg.dev_mode,
        db = %cfg.db_path.display(),
        "COS Rust engine online"
    );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("COS Rust engine stopped cleanly");
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received");
}
