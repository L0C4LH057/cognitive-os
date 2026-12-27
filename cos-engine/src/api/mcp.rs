use axum::{extract::State, Json};
use serde_json::{json, Value};
use std::sync::Arc;

use crate::auth::AuthUser;
use crate::mcp;
use crate::state::AppState;

pub async fn list_tools(_user: AuthUser) -> Json<Value> {
    Json(json!({ "tools": mcp::tools::tool_definitions() }))
}

pub async fn tool_query(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(args): Json<Value>,
) -> Json<Value> {
    match mcp::tools::call_tool(&state, &user.id, "query_knowledge_graph", &args).await {
        Ok(v) => Json(v),
        Err(e) => Json(json!({ "error": format!("{e:?}") })),
    }
}

pub async fn tool_stats(State(state): State<Arc<AppState>>, user: AuthUser) -> Json<Value> {
    match mcp::tools::call_tool(&state, &user.id, "get_graph_stats_internal", &json!({})).await {
        Ok(v) => Json(v),
        Err(_) => {
            // Backwards-compatible alias mapping directly to get_wakeup_context
            let v = mcp::tools::call_tool(&state, &user.id, "get_wakeup_context", &json!({}))
                .await
                .unwrap_or_else(|_| json!({}));
            Json(v)
        }
    }
}

pub async fn tool_domain_nodes(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(args): Json<Value>,
) -> Json<Value> {
    match mcp::tools::call_tool(&state, &user.id, "get_domain_nodes", &args).await {
        Ok(v) => Json(v),
        Err(e) => Json(json!({ "error": format!("{e:?}") })),
    }
}

pub async fn tool_find_connections(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(args): Json<Value>,
) -> Json<Value> {
    match mcp::tools::call_tool(&state, &user.id, "find_connections", &args).await {
        Ok(v) => Json(v),
        Err(e) => Json(json!({ "error": format!("{e:?}") })),
    }
}

/// HTTP MCP JSON-RPC 2.0 endpoint delegating directly to the shared `crate::mcp` core.
pub async fn json_rpc_handler(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(payload): Json<Value>,
) -> Json<Value> {
    match mcp::handle_json_rpc(state, &user.id, &payload).await {
        Some(resp) => Json(resp),
        None => Json(json!({ "jsonrpc": "2.0", "result": null })),
    }
}
