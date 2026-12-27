pub mod resources;
pub mod stdio;
pub mod tools;

use serde_json::{json, Value};
use std::sync::Arc;

use crate::state::AppState;

pub const DEFAULT_PROTOCOL_VERSION: &str = "2024-11-05";

/// Shared JSON-RPC 2.0 dispatcher used identically by HTTP (`POST /api/mcp`) and stdio (`cos-engine mcp`).
/// Returns `None` for notifications (requests without an `id`, or `notifications/*`), per JSON-RPC 2.0.
pub async fn handle_json_rpc(state: Arc<AppState>, user_id: &str, payload: &Value) -> Option<Value> {
    let method = payload.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let id = payload.get("id").cloned();

    // JSON-RPC 2.0 notifications have no `id` and MUST NOT receive a response.
    if method.starts_with("notifications/") || id.is_none() {
        return None;
    }
    let id = id.unwrap_or(Value::Null);
    let params = payload.get("params").cloned().unwrap_or_else(|| json!({}));

    let result = match method {
        "initialize" => {
            let negotiated = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or(DEFAULT_PROTOCOL_VERSION);
            json!({
                "protocolVersion": negotiated,
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false }
                },
                "serverInfo": {
                    "name": "cognitive-os",
                    "version": env!("CARGO_PKG_VERSION")
                }
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools::tool_definitions() }),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match tools::call_tool(&state, user_id, name, &args).await {
                Ok(out) => json!({
                    "content": [{ "type": "text", "text": serde_json::to_string_pretty(&out).unwrap_or_else(|_| out.to_string()) }]
                }),
                Err(tools::ToolError::Unknown(msg)) => {
                    return Some(error_response(id, -32601, &msg));
                }
                Err(tools::ToolError::InvalidArgs(msg)) => {
                    return Some(error_response(id, -32602, &msg));
                }
                Err(tools::ToolError::Execution(msg)) => json!({
                    "isError": true,
                    "content": [{ "type": "text", "text": msg }]
                }),
            }
        }
        "resources/list" => json!({ "resources": resources::resource_definitions() }),
        "resources/read" => {
            let uri = params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
            match resources::read_resource(&state, user_id, uri) {
                Ok(contents) => json!({ "contents": contents }),
                Err(msg) => return Some(error_response(id, -32002, &msg)),
            }
        }
        _ => {
            return Some(error_response(id, -32601, &format!("Method not found: {method}")));
        }
    };

    Some(json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    }))
}

pub fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    })
}
