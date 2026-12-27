use serde_json::{json, Value};

use crate::db::repo;
use crate::intelligence::aaak;
use crate::state::AppState;

pub fn resource_definitions() -> Value {
    json!([
        {
            "uri": "cos://wakeup",
            "name": "AAAK Wake-Up Context",
            "description": "Ultra-compact compressed snapshot of the user's knowledge graph (<200 tokens).",
            "mimeType": "text/plain"
        },
        {
            "uri": "cos://stats",
            "name": "Brain Statistics",
            "description": "Live node, edge, and tunnel counts, cognitive coherence (kappa), and domain distribution.",
            "mimeType": "application/json"
        },
        {
            "uri": "cos://tunnels",
            "name": "Cross-Domain Tunnels",
            "description": "Emergent NPMI bridges connecting distinct life domains.",
            "mimeType": "application/json"
        },
        {
            "uri": "cos://insights",
            "name": "Life Mirror Insights",
            "description": "Latest persisted Connection, Pattern, and Evolution insights.",
            "mimeType": "application/json"
        }
    ])
}

pub fn read_resource(state: &AppState, user_id: &str, uri: &str) -> Result<Value, String> {
    match uri {
        "cos://wakeup" => {
            let text = aaak::build_aaak_prompt(&state.graph, user_id, state.config.aaak_token_target);
            Ok(json!([{
                "uri": uri,
                "mimeType": "text/plain",
                "text": text
            }]))
        }
        "cos://stats" => {
            let s = state.graph.stats(user_id);
            let c = state.graph.coherence(user_id);
            let data = json!({ "stats": s, "coherence": c });
            Ok(json!([{
                "uri": uri,
                "mimeType": "application/json",
                "text": serde_json::to_string_pretty(&data).unwrap_or_default()
            }]))
        }
        "cos://tunnels" => {
            let tunnels = state
                .graph
                .discover_tunnels(user_id, None, state.config.tunnel_discovery_threshold)
                .map_err(|e| e.to_string())?;
            Ok(json!([{
                "uri": uri,
                "mimeType": "application/json",
                "text": serde_json::to_string_pretty(&tunnels).unwrap_or_default()
            }]))
        }
        "cos://insights" => {
            let insights = repo::list_insights(&state.db, user_id, None, None, 20, 0)
                .map_err(|e| e.to_string())?;
            Ok(json!([{
                "uri": uri,
                "mimeType": "application/json",
                "text": serde_json::to_string_pretty(&insights).unwrap_or_default()
            }]))
        }
        _ => Err(format!("Resource not found: {uri}")),
    }
}
