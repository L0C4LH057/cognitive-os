pub mod core_routes;
pub mod ingest;
pub mod mcp;

use axum::{
    http::{header, Method},
    routing::{get, post},
    Json, Router,
};
use serde_json::json;
use std::sync::Arc;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

use crate::state::AppState;

pub fn build_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT]);

    let max_body = state.config.max_file_size_bytes + (2 * 1024 * 1024);

    Router::new()
        .route("/health", get(health))
        // Auth
        .route("/api/auth/verify", post(core_routes::verify_auth))
        // Ingestion
        .route("/api/ingest/upload", post(ingest::upload_file))
        .route("/api/ingest/text", post(ingest::ingest_text))
        .route("/api/ingest/status/{file_id}", get(ingest::get_status))
        .route("/api/ingest/history", get(ingest::get_history))
        // Graph
        .route("/api/graph/full", get(core_routes::get_full_graph))
        .route("/api/graph/stats", get(core_routes::get_graph_stats))
        .route("/api/graph/node/{node_id}/neighborhood", get(core_routes::get_neighborhood))
        .route("/api/graph/tunnels", get(core_routes::get_tunnels))
        .route("/api/graph/timeline", get(core_routes::get_timeline))
        // Insights
        .route("/api/insights/feed", get(core_routes::get_insights_feed))
        .route("/api/insights/digest", get(core_routes::get_weekly_digest))
        .route("/api/insights/{insight_id}/pin", post(core_routes::pin_insight))
        .route("/api/insights/{insight_id}/dismiss", post(core_routes::dismiss_insight))
        // Conversation
        .route("/api/conversation/message", post(core_routes::send_message))
        .route("/api/conversation/suggestions", get(core_routes::get_suggestions))
        .route("/api/conversation/sessions", get(core_routes::list_sessions))
        .route("/api/conversation/sessions/{session_id}", get(core_routes::get_session_messages))
        // Domains
        .route("/api/domains/{domain_name}/summary", get(core_routes::get_domain_summary))
        // Metabolism
        .route("/api/metabolism/run/{pass_type}", post(core_routes::trigger_metabolism))
        .route("/api/metabolism/coherence", get(core_routes::get_coherence))
        // MCP (REST + JSON-RPC 2.0)
        .route("/api/mcp", post(mcp::json_rpc_handler))
        .route("/api/mcp/tools", get(mcp::list_tools))
        .route("/api/mcp/tools/query_knowledge_graph", post(mcp::tool_query))
        .route("/api/mcp/tools/get_graph_stats", post(mcp::tool_stats))
        .route("/api/mcp/tools/get_domain_nodes", post(mcp::tool_domain_nodes))
        .route("/api/mcp/tools/find_connections", post(mcp::tool_find_connections))
        .layer(RequestBodyLimitLayer::new(max_body))
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn health(axum::extract::State(state): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(json!({
        "status": "alive",
        "system": "COS",
        "engine": "rust",
        "version": env!("CARGO_PKG_VERSION"),
        "llm_providers": state.llm.provider_names(),
    }))
}
