use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::Arc;
use uuid::Uuid;

use crate::db::repo;
use crate::ingestion;
use crate::intelligence::{aaak, retrieval};
use crate::metabolism;
use crate::state::AppState;

#[derive(Debug)]
pub enum ToolError {
    Unknown(String),
    InvalidArgs(String),
    Execution(String),
}

pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "get_wakeup_context",
            "description": "Return the ultra-compact AAAK world-state snapshot (<200 tokens), brain stats, and coherence score. Call at the start of a session to orient quickly.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "token_target": { "type": "integer", "description": "Optional token budget (default 200).", "default": 200 }
                }
            }
        },
        {
            "name": "query_knowledge_graph",
            "description": "Hybrid FTS5 BM25 + graph spreading-activation search (RRF) over the user's personal knowledge graph and verbatim Drawers, with real citations.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Natural language query or keywords." },
                    "max_nodes": { "type": "integer", "default": 10 }
                },
                "required": ["query"]
            }
        },
        {
            "name": "remember_note",
            "description": "Persist a new note, decision, fact, or insight into Cognitive OS as an immutable Drawer, extract triples, update the bi-temporal graph, discover NPMI tunnels, and save generated insights.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": { "type": "string", "description": "Note content to store and compile (min 15 chars)." },
                    "title": { "type": "string", "description": "Optional short title for the Drawer." }
                },
                "required": ["text"]
            }
        },
        {
            "name": "get_domain_nodes",
            "description": "List all knowledge nodes in a life domain (goals, finance, projects, people, personal, knowledge).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "domain": { "type": "string" }
                },
                "required": ["domain"]
            }
        },
        {
            "name": "get_node_neighborhood",
            "description": "Inspect a specific knowledge node and its direct weighted neighbors/edges.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "node_id": { "type": "string" }
                },
                "required": ["node_id"]
            }
        },
        {
            "name": "find_connections",
            "description": "Find shared bridge nodes and cross-domain tunnels connecting two concepts.",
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
            "name": "get_tunnels",
            "description": "Return discovered cross-domain NPMI tunnels bridging distinct life domains.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "get_insights",
            "description": "Read persisted Life Mirror insights (connections, patterns, evolution, tensions).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "domain": { "type": "string" },
                    "insight_type": { "type": "string" },
                    "limit": { "type": "integer", "default": 15 }
                }
            }
        },
        {
            "name": "run_metabolism",
            "description": "Run a self-healing knowledge metabolism pass (lint, decay, resurface, horizon) and return coherence (kappa) delta.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pass_type": {
                        "type": "string",
                        "enum": ["lint", "decay", "resurface", "horizon"]
                    }
                },
                "required": ["pass_type"]
            }
        }
    ])
}

pub async fn call_tool(
    state: &Arc<AppState>,
    user_id: &str,
    name: &str,
    args: &Value,
) -> Result<Value, ToolError> {
    match name {
        "get_wakeup_context" => {
            let target = args
                .get("token_target")
                .and_then(|v| v.as_u64())
                .map(|v| (v as usize).clamp(40, 1000))
                .unwrap_or(state.config.aaak_token_target);
            let s = state.graph.stats(user_id);
            let c = state.graph.coherence(user_id);
            let prompt = aaak::build_aaak_prompt(&state.graph, user_id, target);
            Ok(json!({
                "aaak_prompt": prompt,
                "stats": s,
                "coherence": c,
            }))
        }
        "query_knowledge_graph" => {
            let q = args
                .get("query")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| ToolError::InvalidArgs("Missing required string argument 'query'".into()))?;
            let max_n = args
                .get("max_nodes")
                .and_then(|v| v.as_u64())
                .unwrap_or(10)
                .clamp(1, 50) as usize;
            let r = retrieval::hybrid_retrieve(&state.db, &state.graph, user_id, q, max_n);
            let prompt = aaak::build_aaak_prompt(&state.graph, user_id, state.config.aaak_token_target);
            Ok(json!({
                "context": r.context_text,
                "node_ids": r.node_ids,
                "citations": r.citations,
                "aaak_prompt": prompt,
            }))
        }
        "remember_note" => {
            let text = args
                .get("text")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::InvalidArgs("Missing required string argument 'text'".into()))?;
            if text.trim().len() < 15 {
                return Err(ToolError::InvalidArgs(
                    "Note 'text' must be at least 15 characters".into(),
                ));
            }
            let file_id = Uuid::new_v4().to_string();
            let raw_title = args.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let slug = sanitize_title(raw_title);
            let original_name = if slug.is_empty() {
                format!("mcp_note_{}.md", &file_id[..8])
            } else {
                format!("{slug}.md")
            };
            let storage_key = format!("users/{user_id}/files/{file_id}/{original_name}");
            let storage_path = state.config.uploads_dir.join(&storage_key);
            if let Some(parent) = storage_path.parent() {
                tokio::fs::create_dir_all(parent)
                    .await
                    .map_err(|e| ToolError::Execution(format!("Failed to create drawer dir: {e}")))?;
            }
            tokio::fs::write(&storage_path, text.as_bytes())
                .await
                .map_err(|e| ToolError::Execution(format!("Failed to write drawer: {e}")))?;

            repo::create_source_file(
                &state.db,
                &file_id,
                user_id,
                &original_name,
                &original_name,
                "md",
                "text/markdown",
                text.len() as i64,
                &storage_key,
            )
            .map_err(|e| ToolError::Execution(e.to_string()))?;

            let summary = ingestion::run_pipeline(
                state.clone(),
                user_id.to_string(),
                file_id,
                storage_path,
                original_name,
            )
            .await
            .map_err(ToolError::Execution)?;

            Ok(json!({
                "file_id": summary.file_id,
                "domain": summary.domain,
                "facts_extracted": summary.facts_extracted,
                "facts_updated": summary.facts_updated,
                "facts_reinforced": summary.facts_reinforced,
                "nodes_created": summary.nodes_created,
                "edges_created": summary.edges_created,
                "tunnels_discovered": summary.tunnels_discovered,
                "insights_created": summary.insights_created,
            }))
        }
        "get_domain_nodes" => {
            let d = args
                .get("domain")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| ToolError::InvalidArgs("Missing required string argument 'domain'".into()))?;
            let nodes = state.graph.get_nodes(user_id, Some(d), None, None);
            Ok(json!({ "domain": d, "count": nodes.len(), "nodes": nodes }))
        }
        "get_node_neighborhood" => {
            let node_id = args
                .get("node_id")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| ToolError::InvalidArgs("Missing required string argument 'node_id'".into()))?;
            let activation = state.graph.spreading_activation(
                user_id,
                &[node_id.to_string()],
                state.config.spreading_activation_max_depth.min(2),
                state.config.spreading_activation_decay,
            );
            let node_map = state.graph.get_node_map(user_id);
            let center = node_map.get(node_id).cloned();
            let neighbors: Vec<_> = activation
                .into_iter()
                .filter_map(|(id, score)| node_map.get(&id).map(|n| json!({ "node": n, "activation": score })))
                .collect();
            let edges = state.graph.get_edges(user_id, Some(node_id), None, None);
            Ok(json!({
                "center_node": center,
                "neighbors": neighbors,
                "edges": edges,
            }))
        }
        "find_connections" => {
            let ca = args.get("concept_a").and_then(|v| v.as_str()).unwrap_or("");
            let cb = args.get("concept_b").and_then(|v| v.as_str()).unwrap_or("");
            if ca.trim().is_empty() || cb.trim().is_empty() {
                return Err(ToolError::InvalidArgs(
                    "Both 'concept_a' and 'concept_b' are required".into(),
                ));
            }
            let a = retrieval::hybrid_retrieve(&state.db, &state.graph, user_id, ca, 10);
            let b = retrieval::hybrid_retrieve(&state.db, &state.graph, user_id, cb, 10);
            let sa: HashSet<&str> = a.node_ids.iter().map(|s| s.as_str()).collect();
            let sb: HashSet<&str> = b.node_ids.iter().map(|s| s.as_str()).collect();
            let shared: Vec<String> = sa.intersection(&sb).map(|s| (*s).to_string()).collect();
            let tunnels = state
                .graph
                .discover_tunnels(user_id, None, state.config.tunnel_discovery_threshold)
                .unwrap_or_default();
            Ok(json!({
                "concept_a_nodes": a.node_ids,
                "concept_b_nodes": b.node_ids,
                "shared_bridge_nodes": shared,
                "tunnels": tunnels,
            }))
        }
        "get_tunnels" => {
            let tunnels = state
                .graph
                .discover_tunnels(user_id, None, state.config.tunnel_discovery_threshold)
                .map_err(|e| ToolError::Execution(e.to_string()))?;
            Ok(json!({ "count": tunnels.len(), "tunnels": tunnels }))
        }
        "get_insights" => {
            let domain = args.get("domain").and_then(|v| v.as_str());
            let itype = args.get("insight_type").and_then(|v| v.as_str());
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(15)
                .clamp(1, 50) as usize;
            let insights = repo::list_insights(&state.db, user_id, domain, itype, limit, 0)
                .map_err(|e| ToolError::Execution(e.to_string()))?;
            Ok(json!({ "count": insights.len(), "insights": insights }))
        }
        "run_metabolism" => {
            let pass = args
                .get("pass_type")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::InvalidArgs("Missing required string argument 'pass_type'".into()))?;
            let valid = ["lint", "decay", "resurface", "horizon"];
            if !valid.contains(&pass) {
                return Err(ToolError::InvalidArgs(format!(
                    "Invalid pass_type '{pass}'. Choose from: {valid:?}"
                )));
            }
            let res = metabolism::run_pass(state, user_id, pass)
                .await
                .map_err(ToolError::Execution)?;
            serde_json::to_value(res).map_err(|e| ToolError::Execution(e.to_string()))
        }
        other => Err(ToolError::Unknown(format!("Unknown tool: {other}"))),
    }
}

fn sanitize_title(raw: &str) -> String {
    raw.trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .chars()
        .take(64)
        .collect()
}
