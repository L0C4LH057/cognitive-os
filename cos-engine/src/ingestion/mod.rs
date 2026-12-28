pub mod classifier;
pub mod extractor;
pub mod linker;
pub mod parser;
pub mod reconcile;

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

use crate::db::models::{ExtractedFact, GraphEdge, GraphNode};
use crate::db::repo;
use crate::intelligence::insights;
use crate::state::AppState;

pub struct IngestSummary {
    pub file_id: String,
    pub domain: String,
    pub facts_extracted: usize,
    pub facts_updated: usize,
    pub facts_reinforced: usize,
    pub nodes_created: usize,
    pub edges_created: usize,
    pub tunnels_discovered: usize,
    pub insights_created: usize,
}

/// Complete, unified ingestion pipeline:
/// Parse -> Classify -> Extract -> Link -> Reconcile -> Write SQLite+petgraph -> NPMI Tunnels -> Persist Insights.
pub async fn run_pipeline(
    state: Arc<AppState>,
    user_id: String,
    file_id: String,
    storage_path: std::path::PathBuf,
    original_name: String,
) -> Result<IngestSummary, String> {
    if let Err(e) = repo::update_file_status(&state.db, &file_id, "reading", None) {
        return Err(e.to_string());
    }

    // 1. Parse raw Drawer text (pure Rust, blocking-safe)
    let path_clone = storage_path.clone();
    let name_clone = original_name.clone();
    let parsed = tokio::task::spawn_blocking(move || parser::parse_file(Path::new(&path_clone), &name_clone))
        .await
        .map_err(|e| format!("parser task join error: {e}"))?;

    let text = match parsed {
        Ok(p) if p.text.trim().len() >= 15 => p.text,
        Ok(_) => {
            let msg = "Could not extract readable text from file.";
            let _ = repo::update_file_status(&state.db, &file_id, "failed", Some(msg));
            return Err(msg.into());
        }
        Err(e) => {
            let _ = repo::update_file_status(&state.db, &file_id, "failed", Some(&e));
            return Err(e);
        }
    };

    let preview: String = text.chars().take(500).collect();

    // 2. Classify domain
    let _ = repo::update_file_status(&state.db, &file_id, "classifying", None);
    let (domain, confidence) = classifier::classify_domain(&text, &original_name, &state.llm).await;

    // 3. Extract semantic triples (zero-LLM fast path, LLM fallback when ambiguous)
    let _ = repo::update_file_status(&state.db, &file_id, "extracting", None);
    let raw_facts = if confidence >= state.config.zero_llm_confidence_threshold || !state.llm.available() {
        extractor::extract_facts_fast(&text, &domain)
    } else {
        extractor::extract_facts_llm(&text, &domain, &original_name, &state.llm).await
    };

    // 4. Link entities & write unified SQLite + petgraph
    let _ = repo::update_file_status(&state.db, &file_id, "connecting", None);
    let _ = state.graph.ensure_wing_node(&user_id, &domain);
    let existing_nodes = state.graph.get_nodes(&user_id, None, None, None);

    let now = repo::now_iso();
    let mut active_facts = repo::list_active_facts(&state.db, &user_id).unwrap_or_default();
    let mut superseded_events: Vec<reconcile::SupersededEvent> = Vec::new();
    let mut touched_node_ids = HashSet::new();
    let mut facts_written = 0usize;
    let mut facts_updated = 0usize;
    let mut facts_reinforced = 0usize;
    let mut edges_written = 0usize;

    let wing_id = format!("{user_id}:{domain}");

    for rf in &raw_facts {
        let head_id = linker::resolve_entity_id(&user_id, &rf.head, &domain, &existing_nodes);
        let tail_id = linker::resolve_entity_id(&user_id, &rf.tail, &domain, &existing_nodes);

        // Atomic bi-temporal reconciliation: ADD / NOOP (reinforce) / UPDATE (invalidate old)
        let action = reconcile::decide(
            &active_facts,
            &rf.head,
            &rf.relation,
            &rf.tail,
            rf.confidence,
            &domain,
        );

        let should_insert_fact = match action {
            reconcile::ReconcileAction::Noop {
                existing_fact_id,
                new_confidence,
            } => {
                let _ = repo::reinforce_fact(&state.db, &existing_fact_id, new_confidence, &now);
                facts_reinforced += 1;
                false
            }
            reconcile::ReconcileAction::Update { invalidated } => {
                reconcile::apply_invalidation(&state.db, &state.graph, &user_id, &invalidated, &now);
                let invalid_ids: HashSet<&str> =
                    invalidated.iter().map(|e| e.fact_id.as_str()).collect();
                active_facts.retain(|f| !invalid_ids.contains(f.id.as_str()));
                facts_updated += invalidated.len();
                superseded_events.extend(invalidated);
                true
            }
            reconcile::ReconcileAction::Add => true,
        };

        if should_insert_fact {
            let fact = ExtractedFact {
                id: Uuid::new_v4().to_string(),
                user_id: user_id.clone(),
                source_file_id: Some(file_id.clone()),
                head_entity: rf.head.clone(),
                head_node_id: Some(head_id.clone()),
                relation: rf.relation.clone(),
                tail_entity: rf.tail.clone(),
                tail_node_id: Some(tail_id.clone()),
                domain: domain.clone(),
                confidence: rf.confidence,
                valid_from: now.clone(),
                valid_until: None,
                is_atemporal: !rf.is_temporal,
                last_verified: now.clone(),
                decay_rate: state.config.confidence_decay_rate,
                is_stale: false,
                source_text: rf.source_text.clone(),
                extraction_method: rf.method.clone(),
                created_at: now.clone(),
            };
            if repo::insert_fact(&state.db, &fact).is_ok() {
                facts_written += 1;
                active_facts.push(fact);
            }
        }

        let head_node = GraphNode {
            id: head_id.clone(),
            user_id: user_id.clone(),
            label: rf.head.clone(),
            node_type: "room".into(),
            domain: domain.clone(),
            description: rf.source_text.clone(),
            confidence: rf.confidence,
            source_ids: vec![file_id.clone()],
            fact_count: 1,
            born_at: now.clone(),
            updated_at: now.clone(),
        };
        let tail_node = GraphNode {
            id: tail_id.clone(),
            user_id: user_id.clone(),
            label: rf.tail.clone(),
            node_type: "room".into(),
            domain: domain.clone(),
            description: String::new(),
            confidence: rf.confidence.min(0.85),
            source_ids: vec![file_id.clone()],
            fact_count: 1,
            born_at: now.clone(),
            updated_at: now.clone(),
        };

        let _ = state.graph.upsert_node(&head_node);
        let _ = state.graph.upsert_node(&tail_node);
        touched_node_ids.insert(head_id.clone());
        touched_node_ids.insert(tail_id.clone());

        let edge = GraphEdge {
            source: head_id.clone(),
            target: tail_id.clone(),
            relation: rf.relation.clone(),
            weight: rf.confidence,
            edge_type: "semantic".into(),
            co_occur: 1,
            valid_from: now.clone(),
            valid_until: None,
            ingested_at: now.clone(),
        };
        if state.graph.upsert_edge(&user_id, &edge).is_ok() {
            edges_written += 1;
        }

        // Connect top rooms to their domain Wing so the Spatial Palace forms a real graph
        let wing_edge = GraphEdge {
            source: wing_id.clone(),
            target: head_id,
            relation: "CONTAINS".into(),
            weight: 0.75,
            edge_type: "hierarchy".into(),
            co_occur: 1,
            valid_from: now.clone(),
            valid_until: None,
            ingested_at: now.clone(),
        };
        let _ = state.graph.upsert_edge(&user_id, &wing_edge);
    }

    // 5. Incremental NPMI Tunnel discovery
    let tunnels = state
        .graph
        .discover_tunnels(&user_id, Some(&touched_node_ids), state.config.tunnel_discovery_threshold)
        .unwrap_or_default();

    let mut tunnels_written = 0usize;
    for t in tunnels.iter().take(10) {
        let short_a = &t.source_id[..t.source_id.len().min(20)];
        let short_b = &t.target_id[..t.target_id.len().min(20)];
        let tunnel_id = format!("{user_id}:tunnel-{short_a}-{short_b}");
        let desc = format!(
            "{} <-> {}: {} <-> {}",
            t.source_domain, t.target_domain, t.source_label, t.target_label
        );
        let t_node = GraphNode {
            id: tunnel_id.clone(),
            user_id: user_id.clone(),
            label: format!("{} ↔ {}", t.source_label, t.target_label),
            node_type: "tunnel".into(),
            domain: "tunnel".into(),
            description: desc,
            confidence: t.mutual_information,
            source_ids: vec![file_id.clone()],
            fact_count: 1,
            born_at: now.clone(),
            updated_at: now.clone(),
        };
        let _ = state.graph.upsert_node(&t_node);
        let _ = state.graph.upsert_edge(
            &user_id,
            &GraphEdge {
                source: t.source_id.clone(),
                target: tunnel_id.clone(),
                relation: "TUNNEL".into(),
                weight: t.mutual_information,
                edge_type: "tunnel".into(),
                co_occur: 1,
                valid_from: now.clone(),
                valid_until: None,
                ingested_at: now.clone(),
            },
        );
        let _ = state.graph.upsert_edge(
            &user_id,
            &GraphEdge {
                source: t.target_id.clone(),
                target: tunnel_id,
                relation: "TUNNEL".into(),
                weight: t.mutual_information,
                edge_type: "tunnel".into(),
                co_occur: 1,
                valid_from: now.clone(),
                valid_until: None,
                ingested_at: now.clone(),
            },
        );
        tunnels_written += 1;
    }

    // 6. Finalize Drawer metadata + FTS5 index BEFORE generating insights
    let _ = repo::finalize_source_file(
        &state.db,
        &file_id,
        &user_id,
        &original_name,
        &domain,
        confidence,
        &preview,
        &text,
        facts_written as i64,
        touched_node_ids.len() as i64,
        edges_written as i64,
        tunnels_written as i64,
    );

    // 7. Generate AND PERSIST insights (including real bi-temporal Evolution insights!)
    let mut evolution_insights = 0usize;
    for ev in superseded_events.iter().take(5) {
        let title = format!("Updated: {} ({})", ev.head, ev.relation);
        let body = format!(
            "\"{}\" changed from \"{}\" to \"{}\". Previous record was archived with valid_until set so history stays intact.",
            ev.head, ev.old_tail, ev.new_tail
        );
        let mut nids = Vec::new();
        if let Some(ref h) = ev.head_node_id {
            nids.push(h.clone());
        }
        if repo::insert_insight(
            &state.db,
            &user_id,
            "evolution",
            &title,
            &body,
            Some(&ev.domain),
            None,
            &nids,
            std::slice::from_ref(&file_id),
            0.88,
        )
        .is_ok()
        {
            evolution_insights += 1;
        }
    }

    let node_list: Vec<String> = touched_node_ids.iter().cloned().collect();
    let insights_created = evolution_insights
        + insights::generate_and_persist_insights(
            &state,
            &user_id,
            &node_list,
            &domain,
            &file_id,
            &tunnels,
        )
        .await;

    Ok(IngestSummary {
        file_id,
        domain,
        facts_extracted: facts_written,
        facts_updated,
        facts_reinforced,
        nodes_created: touched_node_ids.len(),
        edges_created: edges_written,
        tunnels_discovered: tunnels_written,
        insights_created,
    })
}
