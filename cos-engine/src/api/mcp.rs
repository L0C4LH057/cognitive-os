use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::Arc;

use crate::auth::AuthUser;
use crate::intelligence::{aaak, retrieval};
use crate::state::AppState;

pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "query_knowledge_graph",
            "description": "Hybrid FTS5 + spreading-activation search over the user's personal knowledge graph.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "max_nodes": { "type": "integer", "default": 10 }
                },
                "required": ["query"]
            }
        },
        {
            "name": "get_domain_nodes",
            "description": "List all knowledge nodes in a life domain (goals, finance, projects, people, personal, knowledge).",
            "inputSchema": {
                "type": "object",
                "properties": { "domain": { "type": "string" } },
                "required": ["domain"]
            }
        },
        {
            "name": "find_connections",
            "description": "Find cross-domain connections (tunnels) and shared paths for a concept.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "concept_a": { "type": "string" },
                    "concept_b": { "type": "string" }
                },
                "required": ["concept_a", "concept_b"]
            }
        },
        {
            "name": "get_graph_stats",
            "description": "Return brain statistics, coherence (kappa), and AAAK wake-up snapshot.",
            "inputSchema": { "type": "object", "properties": {} }
        }
    ])
}

pub async fn list_tools(_user: AuthUser) -> Json<Value> {
    Json(json!({ "tools": tool_definitions() }))
}

#[derive(Deserialize)]
pub struct QueryReq {
    pub query: String,
    pub max_nodes: Option<usize>,
}

pub async fn tool_query(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(req): Json<QueryReq>,
) -> Json<Value> {
    let max_n = req.max_nodes.unwrap_or(10).clamp(1, 50);
    let r = retrieval::hybrid_retrieve(&state.db, &state.graph, &user.id, &req.query, max_n);
    let prompt = aaak::build_aaak_prompt(&state.graph, &user.id, state.config.aaak_token_target);
    Json(json!({
        "context": r.context_text,
        "node_ids": r.node_ids,
        "citations": r.citations,
        "aaak_prompt": prompt,
    }))
}

pub async fn tool_stats(State(state): State<Arc<AppState>>, user: AuthUser) -> Json<Value> {
    let s = state.graph.stats(&user.id);
    let c = state.graph.coherence(&user.id);
    let prompt = aaak::build_aaak_prompt(&state.graph, &user.id, state.config.aaak_token_target);
    Json(json!({
        "nodes": s.nodes,
        "edges": s.edges,
        "tunnels": s.tunnels,
        "coherence": c,
        "aaak_prompt": prompt,
    }))
}

#[derive(Deserialize)]
pub struct DomainReq {
    pub domain: String,
}

pub async fn tool_domain_nodes(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(req): Json<DomainReq>,
) -> Json<Value> {
    let nodes = state.graph.get_nodes(&user.id, Some(&req.domain), None, None);
    Json(json!({ "domain": req.domain, "nodes": nodes }))
}

#[derive(Deserialize)]
pub struct ConnectionsReq {
    pub concept_a: String,
    pub concept_b: String,
}

pub async fn tool_find_connections(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(req): Json<ConnectionsReq>,
) -> Json<Value> {
    let a = retrieval::hybrid_retrieve(&state.db, &state.graph, &user.id, &req.concept_a, 10);
    let b = retrieval::hybrid_retrieve(&state.db, &state.graph, &user.id, &req.concept_b, 10);
    let set_a: HashSet<&str> = a.node_ids.iter().map(|s| s.as_str()).collect();
    let set_b: HashSet<&str> = b.node_ids.iter().map(|s| s.as_str()).collect();
    let shared: Vec<String> = set_a.intersection(&set_b).map(|s| (*s).to_string()).collect();
    let tunnels = state
        .graph
        .discover_tunnels(&user.id, None, state.config.tunnel_discovery_threshold)
        .unwrap_or_default();
    Json(json!({
        "concept_a_nodes": a.node_ids,
        "concept_b_nodes": b.node_ids,
        "shared_bridge_nodes": shared,
        "tunnels": tunnels,
    }))
}

/// Real MCP JSON-RPC 2.0 endpoint (`initialize`, `tools/list`, `tools/call`).
pub async fn json_rpc_handler(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(payload): Json<Value>,
) -> Json<Value> {
    let id = payload.get("id").cloned().unwrap_or(Value::Null);
    let method = payload.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let params = payload.get("params").cloned().unwrap_or(json!({}));

    let result = match method {
        "initialize" => json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "cos-engine", "version": env!("CARGO_PKG_VERSION") }
        }),
        "tools/list" => json!({ "tools": tool_definitions() }),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            let out = match name {
                "query_knowledge_graph" => {
                    let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
                    let max_n = args.get("max_nodes").and_then(|v| v.as_u64()).unwrap_or(10) as usize;
                    let r = retrieval::hybrid_retrieve(&state.db, &state.graph, &user.id, q, max_n);
                    json!({ "context": r.context_text, "node_ids": r.node_ids, "citations": r.citations })
                }
                "get_domain_nodes" => {
                    let d = args.get("domain").and_then(|v| v.as_str()).unwrap_or("knowledge");
                    json!({ "nodes": state.graph.get_nodes(&user.id, Some(d), None, None) })
                }
                "find_connections" => {
                    let ca = args.get("concept_a").and_then(|v| v.as_str()).unwrap_or("");
                    let cb = args.get("concept_b").and_then(|v| v.as_str()).unwrap_or("");
                    let a = retrieval::hybrid_retrieve(&state.db, &state.graph, &user.id, ca, 10);
                    let b = retrieval::hybrid_retrieve(&state.db, &state.graph, &user.id, cb, 10);
                    let sa: HashSet<&str> = a.node_ids.iter().map(|s| s.as_str()).collect();
                    let sb: HashSet<&str> = b.node_ids.iter().map(|s| s.as_str()).collect();
                    let shared: Vec<String> = sa.intersection(&sb).map(|s| (*s).to_string()).collect();
                    json!({ "shared_bridge_nodes": shared })
                }
                "get_graph_stats" => {
                    let s = state.graph.stats(&user.id);
                    let c = state.graph.coherence(&user.id);
                    json!({ "nodes": s.nodes, "edges": s.edges, "tunnels": s.tunnels, "kappa": c.kappa })
                }
                _ => {
                    return Json(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32601, "message": format!("Unknown tool: {name}") }
                    }));
                }
            };
            json!({ "content": [{ "type": "text", "text": out.to_string() }] })
        }
        _ => {
            return Json(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }));
        }
    };

    Json(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}
