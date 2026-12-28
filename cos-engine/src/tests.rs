use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use std::collections::HashSet;
use std::sync::Arc;
use tower::ServiceExt;

use crate::api::build_router;
use crate::auth::verify_jwt;
use crate::config::Config;
use crate::db::models::{GraphEdge, GraphNode};
use crate::db::{repo, Database};
use crate::graph::GraphEngine;
use crate::ingestion::{self, classifier, extractor, linker};
use crate::intelligence::{aaak, llm::LLMRouter, retrieval};
use crate::metabolism;
use crate::state::AppState;

fn make_test_state() -> (tempfile::TempDir, Arc<AppState>) {
    let dir = tempfile::tempdir().unwrap();
    let cfg = Config::for_test(dir.path().to_path_buf());
    std::fs::create_dir_all(&cfg.uploads_dir).unwrap();
    let db = Database::open(&cfg.db_path).unwrap();
    let _ = repo::ensure_user(&db, &cfg.dev_user_id, "dev@cos.local");
    let graph = GraphEngine::hydrate(db.clone()).unwrap();
    let llm = LLMRouter::from_config(&cfg);
    (
        dir,
        Arc::new(AppState {
            config: cfg,
            db,
            graph,
            llm,
        }),
    )
}

#[tokio::test]
async fn test_domain_classification() {
    let (_dir, state) = make_test_state();
    let (dom, conf) = classifier::classify_domain(
        "Monthly revenue: ₦450,000. Expenses: ₦55,000. Net profit: ₦395,000. Savings goal.",
        "october_finance.pdf",
        &state.llm,
    )
    .await;
    assert_eq!(dom, "finance");
    assert!(conf >= 0.5);

    let (dom2, _) = classifier::classify_domain(
        "Sprint milestone deliverable roadmap deploy feature v1 for client",
        "project_plan.docx",
        &state.llm,
    )
    .await;
    assert_eq!(dom2, "projects");
}

#[test]
fn test_fast_extraction_and_dedup() {
    let text = "Total revenue: ₦450,000\nTotal revenue: ₦450,000\nClient: CyberNexus\nDeadline: December 2026\nI want to hit 1M monthly by 2026.";
    let facts = extractor::extract_facts_fast(text, "finance");
    assert!(!facts.is_empty());
    let keys: HashSet<String> = facts
        .iter()
        .map(|f| format!("{}|{}|{}", f.head.to_lowercase(), f.relation, f.tail.to_lowercase()))
        .collect();
    assert_eq!(keys.len(), facts.len(), "duplicate facts should be removed");
}

#[test]
fn test_cross_domain_fuzzy_entity_linking() {
    let existing = vec![GraphNode {
        id: "dev:projects-cybernexus".into(),
        user_id: "dev".into(),
        label: "CyberNexus".into(),
        node_type: "room".into(),
        domain: "projects".into(),
        description: String::new(),
        confidence: 0.9,
        source_ids: vec![],
        fact_count: 1,
        born_at: "2026-01-01T00:00:00Z".into(),
        updated_at: "2026-01-01T00:00:00Z".into(),
    }];
    let id = linker::resolve_entity_id("dev", "CyberNexus Innovations", "finance", &existing);
    assert_eq!(id, "dev:projects-cybernexus");
}

#[test]
fn test_coherence_rewards_balance_and_cross_domain_links() {
    let (_dir, state) = make_test_state();
    let uid = &state.config.dev_user_id;
    let now = repo::now_iso();

    // Single-domain graph (should have LOWER coherence than balanced multi-domain graph)
    for i in 0..4 {
        state
            .graph
            .upsert_node(&GraphNode {
                id: format!("single-{i}"),
                user_id: uid.clone(),
                label: format!("Item {i}"),
                node_type: "room".into(),
                domain: "finance".into(),
                description: String::new(),
                confidence: 0.8,
                source_ids: vec!["d1".into()],
                fact_count: 1,
                born_at: now.clone(),
                updated_at: now.clone(),
            })
            .unwrap();
    }
    let kappa_single = state.graph.coherence(uid).kappa;

    // Now add balanced nodes in another domain with cross-domain edges
    for i in 0..4 {
        let nid = format!("proj-{i}");
        state
            .graph
            .upsert_node(&GraphNode {
                id: nid.clone(),
                user_id: uid.clone(),
                label: format!("Proj {i}"),
                node_type: "room".into(),
                domain: "projects".into(),
                description: String::new(),
                confidence: 0.8,
                source_ids: vec!["d1".into()],
                fact_count: 1,
                born_at: now.clone(),
                updated_at: now.clone(),
            })
            .unwrap();
        state
            .graph
            .upsert_edge(
                uid,
                &GraphEdge {
                    source: format!("single-{i}"),
                    target: nid,
                    relation: "FUNDS".into(),
                    weight: 0.9,
                    edge_type: "semantic".into(),
                    co_occur: 1,
                    valid_from: now.clone(),
                    valid_until: None,
                    ingested_at: now.clone(),
                },
            )
            .unwrap();
    }
    let kappa_balanced = state.graph.coherence(uid).kappa;
    assert!(
        kappa_balanced > kappa_single,
        "balanced cross-domain graph ({kappa_balanced}) must beat single-domain graph ({kappa_single})"
    );
}

#[test]
fn test_jwt_verification_rejects_forged_and_default_secret() {
    assert!(verify_jwt("not-a-jwt", "change-me-in-production").is_err());
    assert!(verify_jwt("eyJhbGciOiJub25lIn0.eyJzdWIiOiJhZG1pbiIsImV4cCI6OTk5OTk5OTk5OX0.", "real-strong-secret-key").is_err());
}

#[tokio::test]
async fn test_end_to_end_ingest_persists_insights_and_hybrid_search() {
    let (_dir, state) = make_test_state();
    let uid = state.config.dev_user_id.clone();

    let note_path = state.config.uploads_dir.join("finance_note.txt");
    let content = "Monthly revenue: ₦450,000\nClient: CyberNexus\nSavings goal: ₦1,000,000 by December 2026\nEmeka paid ₦150,000 for WhatsApp automation.";
    std::fs::write(&note_path, content).unwrap();

    repo::create_source_file(
        &state.db,
        "file-1",
        &uid,
        "finance_note.txt",
        "finance_note.txt",
        "txt",
        "text/plain",
        content.len() as i64,
        "finance_note.txt",
    )
    .unwrap();

    let summary = ingestion::run_pipeline(
        state.clone(),
        uid.clone(),
        "file-1".into(),
        note_path,
        "finance_note.txt".into(),
    )
    .await
    .unwrap();

    assert_eq!(summary.domain, "finance");
    assert!(summary.facts_extracted > 0);
    assert!(summary.nodes_created > 0);
    assert!(summary.insights_created > 0, "insights MUST be persisted to SQLite!");

    let insights = repo::list_insights(&state.db, &uid, None, None, 10, 0).unwrap();
    assert!(!insights.is_empty());

    // Hybrid FTS5 + Spreading Activation retrieval
    let retrieved = retrieval::hybrid_retrieve(&state.db, &state.graph, &uid, "CyberNexus revenue", 10);
    assert!(!retrieved.node_ids.is_empty());
    assert!(!retrieved.drawer_hits.is_empty());

    // AAAK prompt within budget
    let aaak_prompt = aaak::build_aaak_prompt(&state.graph, &uid, 200);
    assert!(aaak_prompt.starts_with("BRAIN["));
    assert!(aaak_prompt.len() <= 800);

    // Metabolism lint pass
    let meta = metabolism::run_pass(&state, &uid, "lint").await.unwrap();
    assert_eq!(meta.pass_type, "lint");
}

#[tokio::test]
async fn test_api_routes_smoke() {
    let (_dir, state) = make_test_state();
    let app = build_router(state);

    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let val: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(val["engine"], "rust");

    // Test MCP JSON-RPC tools/list
    let mcp_req = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/list"
    });
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/mcp")
                .header("content-type", "application/json")
                .body(Body::from(mcp_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let val: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(val["result"]["tools"].as_array().unwrap().len(), 9);
}

#[test]
fn test_cli_parsing_and_setup_safety_default() {
    use crate::cli::{parse_args, ClientTarget, Command, SetupScope};

    assert_eq!(
        parse_args(Vec::<String>::new()).unwrap(),
        Command::Serve {
            data_dir: None,
            port: None
        }
    );
    assert_eq!(
        parse_args(vec!["mcp".into()]).unwrap(),
        Command::Mcp { data_dir: None }
    );
    assert_eq!(
        parse_args(vec!["--mcp".into()]).unwrap(),
        Command::Mcp { data_dir: None }
    );

    // No --client/--all defaults to safe dry_run preview
    assert_eq!(
        parse_args(vec!["setup".into()]).unwrap(),
        Command::Setup {
            clients: ClientTarget::all(),
            scope: SetupScope::User,
            dry_run: true,
            data_dir: None,
        }
    );

    assert_eq!(
        parse_args(vec![
            "setup".into(),
            "--client".into(),
            "cursor".into(),
            "--scope".into(),
            "project".into(),
        ])
        .unwrap(),
        Command::Setup {
            clients: vec![ClientTarget::Cursor],
            scope: SetupScope::Project,
            dry_run: false,
            data_dir: None,
        }
    );
}

#[test]
fn test_setup_mergers_preserve_existing_config() {
    use crate::setup::{merge_codex_toml, merge_mcp_json};

    // JSON merge keeps sibling MCP servers intact
    let existing_json = r#"{"mcpServers":{"other":{"command":"echo"}}}"#;
    let merged = merge_mcp_json(existing_json, "/bin/cos-engine", "/home/u/.cognitive-os/data").unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&merged).unwrap();
    assert_eq!(parsed["mcpServers"]["other"]["command"], "echo");
    assert_eq!(parsed["mcpServers"]["cognitive-os"]["args"][0], "mcp");
    assert_eq!(
        parsed["mcpServers"]["cognitive-os"]["env"]["COS_DATA_DIR"],
        "/home/u/.cognitive-os/data"
    );

    // TOML merge is idempotent and preserves other sections
    let existing_toml = "model = \"o3\"\n\n[mcp_servers.other]\ncommand = \"node\"\n";
    let once = merge_codex_toml(existing_toml, "/bin/cos-engine", "/data");
    let twice = merge_codex_toml(&once, "/new/cos-engine", "/new-data");
    assert!(twice.contains("model = \"o3\""));
    assert!(twice.contains("[mcp_servers.other]"));
    assert_eq!(twice.matches("[mcp_servers.cognitive-os]").count(), 1);
    assert!(twice.contains("/new/cos-engine"));
}

#[tokio::test]
async fn test_mcp_core_protocol_and_remember_recall_roundtrip() {
    use crate::mcp::handle_json_rpc;

    let (_dir, state) = make_test_state();
    let uid = state.config.dev_user_id.clone();

    // 1. Notifications MUST return None (no stdout output)
    let notif = serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    assert!(handle_json_rpc(state.clone(), &uid, &notif).await.is_none());

    // 2. Initialize negotiates protocolVersion & advertises tools + resources
    let init = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": { "protocolVersion": "2025-03-26" }
    });
    let init_resp = handle_json_rpc(state.clone(), &uid, &init).await.unwrap();
    assert_eq!(init_resp["result"]["protocolVersion"], "2025-03-26");
    assert!(init_resp["result"]["capabilities"]["tools"].is_object());
    assert!(init_resp["result"]["capabilities"]["resources"].is_object());

    // 3. ping
    let ping = serde_json::json!({ "jsonrpc": "2.0", "id": 2, "method": "ping" });
    assert!(handle_json_rpc(state.clone(), &uid, &ping).await.unwrap()["result"].is_object());

    // 4. remember_note -> query_knowledge_graph round-trip
    let remember = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "remember_note",
            "arguments": {
                "title": "q4_revenue",
                "text": "Monthly revenue: ₦750,000. Client: Acme Labs. Deadline: December 2026."
            }
        }
    });
    let rem_resp = handle_json_rpc(state.clone(), &uid, &remember).await.unwrap();
    let rem_text = rem_resp["result"]["content"][0]["text"].as_str().unwrap();
    let rem_json: serde_json::Value = serde_json::from_str(rem_text).unwrap();
    assert!(rem_json["nodes_created"].as_u64().unwrap() > 0);

    let query = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/call",
        "params": {
            "name": "query_knowledge_graph",
            "arguments": { "query": "Acme revenue" }
        }
    });
    let q_resp = handle_json_rpc(state.clone(), &uid, &query).await.unwrap();
    let q_text = q_resp["result"]["content"][0]["text"].as_str().unwrap();
    assert!(q_text.contains("Acme") || q_text.contains("revenue"));

    // 5. resources/list & resources/read
    let rlist = serde_json::json!({ "jsonrpc": "2.0", "id": 5, "method": "resources/list" });
    let rlist_resp = handle_json_rpc(state.clone(), &uid, &rlist).await.unwrap();
    assert_eq!(rlist_resp["result"]["resources"].as_array().unwrap().len(), 4);

    let rread = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 6,
        "method": "resources/read",
        "params": { "uri": "cos://wakeup" }
    });
    let rread_resp = handle_json_rpc(state.clone(), &uid, &rread).await.unwrap();
    assert!(rread_resp["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .starts_with("BRAIN["));
}

#[tokio::test]
async fn test_bitemporal_fact_reconciliation_add_noop_update() {
    let (_dir, state) = make_test_state();
    let uid = state.config.dev_user_id.clone();

    let write_and_ingest = |name: &'static str, id: &'static str, text: &'static str| {
        let state = state.clone();
        let uid = uid.clone();
        async move {
            let path = state.config.uploads_dir.join(name);
            std::fs::write(&path, text).unwrap();
            repo::create_source_file(
                &state.db, id, &uid, name, name, "txt", "text/plain", text.len() as i64, name,
            )
            .unwrap();
            ingestion::run_pipeline(state, uid, id.into(), path, name.into())
                .await
                .unwrap()
        }
    };

    // 1. ADD initial revenue fact
    let s1 = write_and_ingest(
        "rev_oct.txt",
        "rev-1",
        "Monthly revenue: ₦450,000. Expenses: ₦55,000.",
    )
    .await;
    assert!(s1.facts_extracted >= 1);
    assert_eq!(s1.facts_updated, 0);

    // 2. NOOP reinforce when exact same fact arrives again
    let s2 = write_and_ingest(
        "rev_oct_dup.txt",
        "rev-2",
        "Monthly revenue: ₦450,000. Expenses: ₦55,000.",
    )
    .await;
    assert!(s2.facts_reinforced >= 1, "exact repeat should reinforce via NOOP");
    assert_eq!(s2.facts_updated, 0);

    // 3. UPDATE supersedes old singular fact & closes valid_until + emits evolution insight
    let s3 = write_and_ingest(
        "rev_nov.txt",
        "rev-3",
        "Monthly revenue: ₦750,000. Expenses: ₦60,000.",
    )
    .await;
    assert!(s3.facts_updated >= 1, "changed singular fact should invalidate old value");

    let active = repo::list_active_facts(&state.db, &uid).unwrap();
    let rev_active: Vec<_> = active
        .iter()
        .filter(|f| f.head_entity.to_lowercase().contains("revenue") && f.relation == "HAS_VALUE")
        .collect();
    assert_eq!(rev_active.len(), 1, "only one active revenue fact should remain: {rev_active:?}");
    assert_eq!(rev_active[0].tail_entity, "₦750,000");

    // Verify evolution insight was persisted
    let insights = repo::list_insights(&state.db, &uid, None, Some("evolution"), 20, 0).unwrap();
    assert!(
        insights.iter().any(|i| i.body.contains("450,000") && i.body.contains("750,000")),
        "evolution insight should describe the bi-temporal update"
    );
}
