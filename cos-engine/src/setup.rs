use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

use crate::cli::{ClientTarget, SetupScope};
use crate::config::{user_home_dir, Config};
use crate::db::{repo, Database};
use crate::graph::GraphEngine;

const SERVER_KEY: &str = "cognitive-os";

pub fn config_path_for(client: ClientTarget, scope: SetupScope) -> Result<PathBuf, String> {
    match scope {
        SetupScope::Project => {
            let cwd = std::env::current_dir().map_err(|e| format!("Failed to read cwd: {e}"))?;
            Ok(match client {
                ClientTarget::Claude => cwd.join(".mcp.json"),
                ClientTarget::Cursor => cwd.join(".cursor").join("mcp.json"),
                ClientTarget::Antigravity => cwd.join(".gemini").join("antigravity").join("mcp_config.json"),
                ClientTarget::Codex => cwd.join(".codex").join("config.toml"),
            })
        }
        SetupScope::User => {
            let home = user_home_dir().ok_or_else(|| "Could not determine HOME directory".to_string())?;
            Ok(match client {
                ClientTarget::Claude => home.join(".claude.json"),
                ClientTarget::Cursor => home.join(".cursor").join("mcp.json"),
                ClientTarget::Antigravity => {
                    let cli_path = home.join(".gemini").join("antigravity-cli").join("mcp_config.json");
                    let app_path = home.join(".gemini").join("antigravity").join("mcp_config.json");
                    if cli_path.exists() {
                        cli_path
                    } else {
                        app_path
                    }
                }
                ClientTarget::Codex => home.join(".codex").join("config.toml"),
            })
        }
    }
}

pub fn run_setup(
    clients: &[ClientTarget],
    scope: SetupScope,
    dry_run: bool,
    data_dir_override: Option<PathBuf>,
) -> anyhow::Result<()> {
    let exe_path = std::env::current_exe()?
        .canonicalize()
        .unwrap_or_else(|_| std::env::current_exe().unwrap());
    let cfg = Config::from_env_with_options(data_dir_override, true);
    let data_dir_str = cfg.data_dir.to_string_lossy().to_string();
    let exe_str = exe_path.to_string_lossy().to_string();

    if dry_run {
        println!("COS MCP Setup (DRY RUN — no files modified)\n");
    } else {
        std::fs::create_dir_all(&cfg.uploads_dir)?;
        println!("COS MCP Setup\n");
    }
    println!("  Binary   : {exe_str}");
    println!("  Data dir : {data_dir_str}\n");

    for &client in clients {
        let path = match config_path_for(client, scope) {
            Ok(p) => p,
            Err(e) => {
                println!("  [SKIP] {} — {e}", client.display_name());
                continue;
            }
        };

        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        let updated = match client {
            ClientTarget::Codex => merge_codex_toml(&existing, &exe_str, &data_dir_str),
            _ => merge_mcp_json(&existing, &exe_str, &data_dir_str)
                .map_err(|e| anyhow::anyhow!("{}: {e}", client.display_name()))?,
        };

        if dry_run {
            println!("  [PREVIEW] {} → {}", client.display_name(), path.display());
            if client == ClientTarget::Codex {
                let snippet = codex_toml_block(&exe_str, &data_dir_str);
                for line in snippet.lines() {
                    println!("      {line}");
                }
            } else {
                let snippet = serde_json::to_string_pretty(&json!({
                    "mcpServers": {
                        SERVER_KEY: server_entry_json(&exe_str, &data_dir_str)
                    }
                }))?;
                for line in snippet.lines() {
                    println!("      {line}");
                }
            }
            println!();
        } else {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            if path.exists() && !existing.is_empty() {
                let backup = path.with_extension(format!(
                    "{}.bak",
                    path.extension().and_then(|s| s.to_str()).unwrap_or("cfg")
                ));
                let _ = std::fs::copy(&path, &backup);
            }
            std::fs::write(&path, updated)?;
            println!("  [OK] {} → {}", client.display_name(), path.display());
        }
    }

    if dry_run {
        println!("Run `cos-engine setup --client <claude|cursor|antigravity|codex|all>` to apply.");
    } else {
        println!("\nDone! Restart your AI client(s) to load Cognitive OS MCP tools.");
        println!("Tip: Run `cos-engine doctor` anytime to verify your setup.");
    }

    Ok(())
}

pub fn server_entry_json(exe_path: &str, data_dir: &str) -> Value {
    json!({
        "command": exe_path,
        "args": ["mcp"],
        "env": {
            "COS_DATA_DIR": data_dir
        }
    })
}

/// Non-destructively insert or update `mcpServers["cognitive-os"]` inside an existing JSON config.
pub fn merge_mcp_json(existing: &str, exe_path: &str, data_dir: &str) -> Result<String, String> {
    let mut root: Value = if existing.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(existing).map_err(|e| format!("existing JSON is invalid: {e}"))?
    };

    let obj = root
        .as_object_mut()
        .ok_or_else(|| "existing JSON root must be an object".to_string())?;

    let servers = obj
        .entry("mcpServers".to_string())
        .or_insert_with(|| Value::Object(Map::new()));

    let servers_obj = servers
        .as_object_mut()
        .ok_or_else(|| "'mcpServers' in existing JSON is not an object".to_string())?;

    servers_obj.insert(SERVER_KEY.to_string(), server_entry_json(exe_path, data_dir));

    serde_json::to_string_pretty(&root)
        .map(|s| format!("{s}\n"))
        .map_err(|e| e.to_string())
}

pub fn codex_toml_block(exe_path: &str, data_dir: &str) -> String {
    let cmd = escape_toml_string(exe_path);
    let dir = escape_toml_string(data_dir);
    format!(
        "[mcp_servers.{SERVER_KEY}]\ncommand = \"{cmd}\"\nargs = [\"mcp\"]\n\n[mcp_servers.{SERVER_KEY}.env]\nCOS_DATA_DIR = \"{dir}\"\n"
    )
}

/// Idempotently add or replace `[mcp_servers.cognitive-os]` (and its `.env` table) in Codex's TOML config,
/// preserving all other sections untouched.
pub fn merge_codex_toml(existing: &str, exe_path: &str, data_dir: &str) -> String {
    let header_main = format!("[mcp_servers.{SERVER_KEY}]");
    let header_env = format!("[mcp_servers.{SERVER_KEY}.env]");

    let mut kept = Vec::new();
    let mut skipping = false;

    for line in existing.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if trimmed == header_main || trimmed == header_env {
                skipping = true;
                continue;
            }
            skipping = false;
        }
        if !skipping {
            kept.push(line);
        }
    }

    let mut out = kept.join("\n");
    let out_trimmed = out.trim_end();
    if out_trimmed.is_empty() {
        out = String::new();
    } else {
        out = format!("{out_trimmed}\n\n");
    }
    out.push_str(&codex_toml_block(exe_path, data_dir));
    out
}

fn escape_toml_string(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn run_status(data_dir_override: Option<PathBuf>) -> anyhow::Result<()> {
    let cfg = Config::from_env_with_options(data_dir_override, true);
    let db = Database::open(&cfg.db_path)?;
    let _ = repo::ensure_user(&db, &cfg.dev_user_id, "dev@cos.local");
    let graph = GraphEngine::hydrate(db.clone())?;
    let s = graph.stats(&cfg.dev_user_id);
    let c = graph.coherence(&cfg.dev_user_id);
    let llm = crate::intelligence::llm::LLMRouter::from_config(&cfg);
    let docs = repo::list_source_files(&db, &cfg.dev_user_id, 1000)?.len();

    println!("Cognitive OS Status (v{})", env!("CARGO_PKG_VERSION"));
    println!("  Data dir    : {}", cfg.data_dir.display());
    println!("  Database    : {}", cfg.db_path.display());
    println!("  Drawers     : {docs}");
    println!("  Nodes       : {}", s.nodes);
    println!("  Edges       : {}", s.edges);
    println!("  Tunnels     : {}", s.tunnels);
    println!("  Coherence κ : {:.1}%", c.kappa * 100.0);
    println!(
        "  LLM mode    : {}",
        if llm.available() {
            llm.provider_names().join(" -> ")
        } else {
            "zero-LLM local mode".into()
        }
    );
    Ok(())
}

pub fn run_doctor(data_dir_override: Option<PathBuf>) -> anyhow::Result<()> {
    let cfg = Config::from_env_with_options(data_dir_override, true);
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".into());

    println!("Cognitive OS Doctor (v{})\n", env!("CARGO_PKG_VERSION"));
    println!("  [OK] Binary path      : {exe}");

    match std::fs::create_dir_all(&cfg.uploads_dir) {
        Ok(_) => println!("  [OK] Data directory   : {}", cfg.data_dir.display()),
        Err(e) => println!("  [FAIL] Data directory : {} ({e})", cfg.data_dir.display()),
    }

    match Database::open(&cfg.db_path) {
        Ok(db) => {
            println!("  [OK] SQLite WAL DB    : {}", cfg.db_path.display());
            let fts_ok = db
                .with_conn(|conn| {
                    conn.query_row("SELECT COUNT(*) FROM drawers_fts", [], |r| r.get::<_, i64>(0))
                })
                .is_ok();
            if fts_ok {
                println!("  [OK] FTS5 search      : enabled");
            } else {
                println!("  [FAIL] FTS5 search    : unavailable");
            }
        }
        Err(e) => println!("  [FAIL] SQLite WAL DB  : {e}"),
    }

    println!("\nClient MCP Configs (user scope):");
    for client in ClientTarget::all() {
        match config_path_for(client, SetupScope::User) {
            Ok(path) => {
                let status = inspect_client_config(&path, client);
                println!("  {status:<12} {} ({})", client.display_name(), path.display());
            }
            Err(e) => println!("  [SKIP]       {} ({e})", client.display_name()),
        }
    }
    Ok(())
}

fn inspect_client_config(path: &Path, client: ClientTarget) -> &'static str {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return "[NOT SET]";
    };
    let configured = match client {
        ClientTarget::Codex => raw.contains(&format!("[mcp_servers.{SERVER_KEY}]")),
        _ => raw.contains(&format!("\"{SERVER_KEY}\"")),
    };
    if configured {
        "[CONFIGURED]"
    } else {
        "[NOT SET]"
    }
}
