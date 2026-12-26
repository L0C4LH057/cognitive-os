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
    assert_eq!(val["result"]["tools"].as_array().unwrap().len(), 4);
}
