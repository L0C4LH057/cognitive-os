mod api;
mod auth;
mod cli;
mod config;
mod db;
mod error;
mod graph;
mod ingestion;
mod intelligence;
mod mcp;
mod metabolism;
mod scheduler;
mod setup;
mod state;

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use crate::cli::Command;
use crate::config::Config;
use crate::db::{repo, Database};
use crate::graph::GraphEngine;
use crate::intelligence::llm::LLMRouter;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cmd = match cli::parse_args(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("error: {msg}");
            std::process::exit(2);
        }
    };

    match cmd {
        Command::Help => {
            print!("{}", cli::help_text());
            return Ok(());
        }
        Command::Version => {
            println!("cos-engine {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Command::Setup {
            clients,
            scope,
            dry_run,
            data_dir,
        } => {
            return setup::run_setup(&clients, scope, dry_run, data_dir);
        }
        Command::Status { data_dir } => {
            init_logging(true, "cos_engine=warn");
            return setup::run_status(data_dir);
        }
        Command::Doctor { data_dir } => {
            init_logging(true, "cos_engine=warn");
            return setup::run_doctor(data_dir);
        }
        Command::Mcp { data_dir } => {
            // CRITICAL INVARIANT: in stdio MCP mode, ALL logs MUST go to stderr so stdout stays pure JSON-RPC.
            init_logging(true, "cos_engine=info");
            let state = build_state(data_dir, true, None)?;
            let user_id = state.config.dev_user_id.clone();
            return mcp::stdio::run_stdio(state, user_id).await;
        }
        Command::Serve { data_dir, port } => {
            init_logging(false, "cos_engine=info,tower_http=info");
            let state = build_state(data_dir, false, port)?;
            let cfg = state.config.clone();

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
            return Ok(());
        }
    }
}

fn build_state(
    data_dir: Option<PathBuf>,
    shared_default: bool,
    port_override: Option<u16>,
) -> anyhow::Result<Arc<AppState>> {
    let mut cfg = Config::from_env_with_options(data_dir, shared_default);
    if let Some(p) = port_override {
        cfg.port = p;
    }
    std::fs::create_dir_all(&cfg.uploads_dir)?;

    let db = Database::open(&cfg.db_path)?;
    if cfg.dev_mode {
        let _ = repo::ensure_user(&db, &cfg.dev_user_id, "dev@cos.local");
    }

    let graph = GraphEngine::hydrate(db.clone())?;
    let llm = LLMRouter::from_config(&cfg);

    Ok(Arc::new(AppState {
        config: cfg,
        db,
        graph,
        llm,
    }))
}

fn init_logging(stderr_only: bool, default_filter: &str) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| default_filter.into());
    if stderr_only {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr).with_ansi(false))
            .init();
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer())
            .init();
    }
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received");
}
