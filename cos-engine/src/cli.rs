use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Serve {
        data_dir: Option<PathBuf>,
        port: Option<u16>,
    },
    Mcp {
        data_dir: Option<PathBuf>,
    },
    Setup {
        clients: Vec<ClientTarget>,
        scope: SetupScope,
        dry_run: bool,
        data_dir: Option<PathBuf>,
    },
    Status {
        data_dir: Option<PathBuf>,
    },
    Doctor {
        data_dir: Option<PathBuf>,
    },
    Help,
    Version,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientTarget {
    Claude,
    Cursor,
    Antigravity,
    Codex,
}

impl ClientTarget {
    pub fn all() -> Vec<Self> {
        vec![Self::Claude, Self::Cursor, Self::Antigravity, Self::Codex]
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Cursor => "Cursor",
            Self::Antigravity => "Antigravity",
            Self::Codex => "Codex",
        }
    }

    pub fn parse(raw: &str) -> Result<Vec<Self>, String> {
        match raw.trim().to_lowercase().as_str() {
            "claude" | "claude-code" => Ok(vec![Self::Claude]),
            "cursor" => Ok(vec![Self::Cursor]),
            "antigravity" | "agy" => Ok(vec![Self::Antigravity]),
            "codex" => Ok(vec![Self::Codex]),
            "all" => Ok(Self::all()),
            other => Err(format!(
                "Unknown client '{other}'. Choose: claude, cursor, antigravity, codex, or all."
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupScope {
    User,
    Project,
}

pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String> {
    let items: Vec<String> = args.into_iter().collect();
    if items.is_empty() {
        return Ok(Command::Serve {
            data_dir: None,
            port: None,
        });
    }

    let first = items[0].as_str();
    match first {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "-V" | "--version" | "version" => Ok(Command::Version),
        "serve" => parse_serve(&items[1..]),
        "mcp" | "--mcp" => parse_mcp(&items[1..]),
        "setup" => parse_setup(&items[1..]),
        "status" => parse_simple_data_dir(&items[1..]).map(|d| Command::Status { data_dir: d }),
        "doctor" => parse_simple_data_dir(&items[1..]).map(|d| Command::Doctor { data_dir: d }),
        other if other.starts_with('-') => parse_serve(&items),
        other => Err(format!(
            "Unknown command '{other}'. Run `cos-engine --help` for usage."
        )),
    }
}

fn parse_serve(args: &[String]) -> Result<Command, String> {
    let mut data_dir = None;
    let mut port = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "--data-dir" => {
                i += 1;
                data_dir = Some(PathBuf::from(need_val(args, i, "--data-dir")?));
            }
            "--port" => {
                i += 1;
                let p = need_val(args, i, "--port")?;
                port = Some(p.parse::<u16>().map_err(|_| format!("Invalid port: {p}"))?);
            }
            other => return Err(format!("Unknown flag for serve: {other}")),
        }
        i += 1;
    }
    Ok(Command::Serve { data_dir, port })
}

fn parse_mcp(args: &[String]) -> Result<Command, String> {
    let data_dir = parse_simple_data_dir(args)?;
    Ok(Command::Mcp { data_dir })
}

fn parse_setup(args: &[String]) -> Result<Command, String> {
    let mut clients: Vec<ClientTarget> = Vec::new();
    let mut scope = SetupScope::User;
    let mut dry_run = false;
    let mut data_dir = None;
    let mut explicit_client = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "--client" => {
                i += 1;
                let val = need_val(args, i, "--client")?;
                explicit_client = true;
                for c in ClientTarget::parse(&val)? {
                    if !clients.contains(&c) {
                        clients.push(c);
                    }
                }
            }
            "--all" => {
                explicit_client = true;
                clients = ClientTarget::all();
            }
            "--scope" => {
                i += 1;
                let val = need_val(args, i, "--scope")?;
                scope = match val.as_str() {
                    "user" | "global" => SetupScope::User,
                    "project" | "local" => SetupScope::Project,
                    other => return Err(format!("Invalid scope '{other}'. Choose: user or project.")),
                };
            }
            "--dry-run" => dry_run = true,
            "--data-dir" => {
                i += 1;
                data_dir = Some(PathBuf::from(need_val(args, i, "--data-dir")?));
            }
            other => return Err(format!("Unknown flag for setup: {other}")),
        }
        i += 1;
    }

    // Safety default: if no --client/--all is given, show preview for all clients without writing.
    if !explicit_client {
        clients = ClientTarget::all();
        dry_run = true;
    }

    Ok(Command::Setup {
        clients,
        scope,
        dry_run,
        data_dir,
    })
}

fn parse_simple_data_dir(args: &[String]) -> Result<Option<PathBuf>, String> {
    let mut data_dir = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--data-dir" => {
                i += 1;
                data_dir = Some(PathBuf::from(need_val(args, i, "--data-dir")?));
            }
            other => return Err(format!("Unknown flag: {other}")),
        }
        i += 1;
    }
    Ok(data_dir)
}

fn need_val(args: &[String], i: usize, flag: &str) -> Result<String, String> {
    args.get(i)
        .cloned()
        .ok_or_else(|| format!("Flag '{flag}' requires a value"))
}

pub fn help_text() -> &'static str {
    "\
COS — Cognitive Operating System (Rust Engine)

USAGE:
    cos-engine [COMMAND] [OPTIONS]

COMMANDS:
    serve                 Start the HTTP/SSE API server (default)
    mcp                   Run MCP JSON-RPC 2.0 server over stdio
    setup                 Configure Claude Code, Cursor, Antigravity & Codex
    status                Show brain path, counts, coherence (kappa), and LLM info
    doctor                Verify binary, data dir, SQLite FTS5, and client configs
    help                  Show this help message
    version               Show version

OPTIONS:
    --data-dir <PATH>     Override data directory (default: ~/.cognitive-os/data for mcp/cli)
    --port <PORT>         Override HTTP port for serve (default: 8000)

SETUP OPTIONS:
    --client <NAME>       claude | cursor | antigravity | codex | all
    --all                 Shorthand for --client all
    --scope <SCOPE>       user (default) | project
    --dry-run             Preview changes without writing files

EXAMPLES:
    cos-engine setup                                 # Preview configs for all 4 clients
    cos-engine setup --client claude                 # Install into Claude Code
    cos-engine setup --all                           # Install into all 4 clients
    cos-engine setup --client cursor --scope project # Write .cursor/mcp.json in current repo
    cos-engine status                                # Inspect your shared brain
    cos-engine doctor                                # Diagnose setup
"
}
