use serde_json::Value;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::mcp::{error_response, handle_json_rpc};
use crate::state::AppState;

/// Run the MCP server over newline-delimited JSON-RPC 2.0 on stdin/stdout.
///
/// INVARIANT: Logging MUST be configured to write exclusively to stderr before calling this.
/// Every byte written to stdout MUST be a valid JSON-RPC 2.0 line.
pub async fn run_stdio(state: Arc<AppState>, user_id: String) -> anyhow::Result<()> {
    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let mut lines = BufReader::new(stdin).lines();

    tracing::info!(
        user_id = %user_id,
        db = %state.config.db_path.display(),
        "COS MCP stdio server ready"
    );

    while let Some(line) = lines.next_line().await? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let payload: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = error_response(Value::Null, -32700, &format!("Parse error: {e}"));
                let out = serde_json::to_string(&err)?;
                stdout.write_all(out.as_bytes()).await?;
                stdout.write_all(b"\n").await?;
                stdout.flush().await?;
                continue;
            }
        };

        if let Some(resp) = handle_json_rpc(state.clone(), &user_id, &payload).await {
            let out = serde_json::to_string(&resp)?;
            stdout.write_all(out.as_bytes()).await?;
            stdout.write_all(b"\n").await?;
            stdout.flush().await?;
        }
    }

    tracing::info!("MCP stdio EOF — exiting cleanly");
    Ok(())
}
