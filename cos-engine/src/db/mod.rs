pub mod models;
pub mod repo;

use rusqlite::Connection;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::error::AppResult;

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;
            PRAGMA busy_timeout = 5000;
            PRAGMA cache_size = -16000;
            PRAGMA temp_store = MEMORY;
            ",
        )?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.migrate()?;
        Ok(db)
    }

    pub fn with_conn<F, R>(&self, f: F) -> AppResult<R>
    where
        F: FnOnce(&Connection) -> rusqlite::Result<R>,
    {
        let guard = self.conn.lock().expect("database mutex poisoned");
        Ok(f(&guard)?)
    }

    #[allow(dead_code)]
    pub fn with_conn_mut<F, R>(&self, f: F) -> AppResult<R>
    where
        F: FnOnce(&mut Connection) -> rusqlite::Result<R>,
    {
        let mut guard = self.conn.lock().expect("database mutex poisoned");
        Ok(f(&mut guard)?)
    }

    fn migrate(&self) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute_batch(
                "
                -- Users
                CREATE TABLE IF NOT EXISTS users (
                    id TEXT PRIMARY KEY,
                    email TEXT UNIQUE NOT NULL,
                    display_name TEXT,
                    timezone TEXT DEFAULT 'UTC',
                    active_domains TEXT DEFAULT '[]',
                    brain_age_days INTEGER DEFAULT 0,
                    onboarding_done INTEGER DEFAULT 0,
                    settings TEXT DEFAULT '{}',
                    created_at TEXT NOT NULL
                );

                -- Immutable raw Drawers (uploaded files + notes)
                CREATE TABLE IF NOT EXISTS source_files (
                    id TEXT PRIMARY KEY,
                    user_id TEXT NOT NULL,
                    filename TEXT NOT NULL,
                    original_name TEXT NOT NULL,
                    file_type TEXT,
                    mime_type TEXT,
                    size_bytes INTEGER DEFAULT 0,
                    storage_key TEXT,
                    domain TEXT,
                    classification_confidence REAL DEFAULT 0.0,
                    status TEXT NOT NULL DEFAULT 'queued',
                    error_message TEXT,
                    fact_count INTEGER DEFAULT 0,
                    node_count INTEGER DEFAULT 0,
                    edge_count INTEGER DEFAULT 0,
                    tunnel_count INTEGER DEFAULT 0,
                    extracted_text_preview TEXT,
                    full_text TEXT,
                    created_at TEXT NOT NULL,
                    processed_at TEXT
                );
                CREATE INDEX IF NOT EXISTS idx_source_files_user ON source_files(user_id, created_at DESC);

                -- Unified Knowledge Graph Nodes (replaces split-brain graph.json!)
                CREATE TABLE IF NOT EXISTS graph_nodes (
                    id TEXT PRIMARY KEY,
                    user_id TEXT NOT NULL,
                    label TEXT NOT NULL,
                    node_type TEXT NOT NULL DEFAULT 'room',
                    domain TEXT NOT NULL,
                    description TEXT DEFAULT '',
                    confidence REAL DEFAULT 0.7,
                    source_ids TEXT DEFAULT '[]',
                    fact_count INTEGER DEFAULT 1,
                    born_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_graph_nodes_user_domain ON graph_nodes(user_id, domain);

                -- Bi-temporal Knowledge Graph Edges
                CREATE TABLE IF NOT EXISTS graph_edges (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    user_id TEXT NOT NULL,
                    source_id TEXT NOT NULL,
                    target_id TEXT NOT NULL,
                    relation TEXT NOT NULL,
                    weight REAL DEFAULT 0.5,
                    edge_type TEXT NOT NULL DEFAULT 'semantic',
                    co_occur INTEGER DEFAULT 1,
                    valid_from TEXT NOT NULL,
                    valid_until TEXT,
                    ingested_at TEXT NOT NULL,
                    UNIQUE(user_id, source_id, target_id, relation)
                );
                CREATE INDEX IF NOT EXISTS idx_graph_edges_user ON graph_edges(user_id);
                CREATE INDEX IF NOT EXISTS idx_graph_edges_src ON graph_edges(source_id);
                CREATE INDEX IF NOT EXISTS idx_graph_edges_tgt ON graph_edges(target_id);

                -- Atomic bi-temporal Facts
                CREATE TABLE IF NOT EXISTS extracted_facts (
                    id TEXT PRIMARY KEY,
                    user_id TEXT NOT NULL,
                    source_file_id TEXT,
                    head_entity TEXT NOT NULL,
                    head_node_id TEXT,
                    relation TEXT NOT NULL,
                    tail_entity TEXT NOT NULL,
                    tail_node_id TEXT,
                    domain TEXT NOT NULL,
                    confidence REAL DEFAULT 0.7,
                    valid_from TEXT NOT NULL,
                    valid_until TEXT,
                    is_atemporal INTEGER DEFAULT 0,
                    last_verified TEXT NOT NULL,
                    decay_rate REAL DEFAULT 0.02,
                    is_stale INTEGER DEFAULT 0,
                    source_text TEXT DEFAULT '',
                    extraction_method TEXT DEFAULT 'fast',
                    created_at TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_facts_user_domain ON extracted_facts(user_id, domain);
                CREATE INDEX IF NOT EXISTS idx_facts_head_rel ON extracted_facts(user_id, head_entity, relation);

                -- Persisted Life Mirror Insights
                CREATE TABLE IF NOT EXISTS insights (
                    id TEXT PRIMARY KEY,
                    user_id TEXT NOT NULL,
                    insight_type TEXT NOT NULL,
                    title TEXT NOT NULL,
                    body TEXT NOT NULL,
                    primary_domain TEXT,
                    secondary_domain TEXT,
                    node_ids TEXT DEFAULT '[]',
                    source_file_ids TEXT DEFAULT '[]',
                    confidence REAL DEFAULT 0.7,
                    is_pinned INTEGER DEFAULT 0,
                    is_dismissed INTEGER DEFAULT 0,
                    is_new INTEGER DEFAULT 1,
                    created_at TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_insights_user_created ON insights(user_id, is_dismissed, created_at DESC);

                -- Persisted Conversation Sessions & Messages
                CREATE TABLE IF NOT EXISTS conversation_sessions (
                    id TEXT PRIMARY KEY,
                    user_id TEXT NOT NULL,
                    title TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS conversation_messages (
                    id TEXT PRIMARY KEY,
                    session_id TEXT NOT NULL,
                    user_id TEXT NOT NULL,
                    role TEXT NOT NULL,
                    content TEXT NOT NULL,
                    node_refs TEXT DEFAULT '[]',
                    created_at TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_messages_session ON conversation_messages(session_id, created_at ASC);

                -- Metabolism Audit Log
                CREATE TABLE IF NOT EXISTS metabolism_logs (
                    id TEXT PRIMARY KEY,
                    user_id TEXT NOT NULL,
                    pass_type TEXT NOT NULL,
                    nodes_checked INTEGER DEFAULT 0,
                    facts_updated INTEGER DEFAULT 0,
                    issues_found INTEGER DEFAULT 0,
                    tunnels_found INTEGER DEFAULT 0,
                    kappa_before REAL DEFAULT 0.0,
                    kappa_after REAL DEFAULT 0.0,
                    duration_ms INTEGER DEFAULT 0,
                    summary TEXT DEFAULT '{}',
                    created_at TEXT NOT NULL
                );

                -- Full-Text Search (FTS5) over verbatim Drawers for hybrid RAG
                CREATE VIRTUAL TABLE IF NOT EXISTS drawers_fts USING fts5(
                    file_id UNINDEXED,
                    user_id UNINDEXED,
                    filename,
                    domain,
                    content
                );

                -- Full-Text Search (FTS5) over Nodes
                CREATE VIRTUAL TABLE IF NOT EXISTS nodes_fts USING fts5(
                    node_id UNINDEXED,
                    user_id UNINDEXED,
                    label,
                    domain,
                    description
                );
                ",
            )
        })
    }
}
