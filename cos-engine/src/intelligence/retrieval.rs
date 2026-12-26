use std::collections::{HashMap, HashSet};

use crate::db::models::{DrawerHit, GraphNode};
use crate::db::{repo, Database};
use crate::graph::GraphEngine;

pub struct RetrievedContext {
    pub context_text: String,
    pub node_ids: Vec<String>,
    pub citations: Vec<Citation>,
    #[allow(dead_code)]
    pub nodes: Vec<GraphNode>,
    #[allow(dead_code)]
    pub drawer_hits: Vec<DrawerHit>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Citation {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub kind: String,
}

/// Hybrid retrieval fusing:
///   1. SQLite FTS5 BM25 on Nodes
///   2. SQLite FTS5 BM25 on verbatim Drawers
///   3. Weighted Spreading Activation over petgraph
/// Combined via Reciprocal Rank Fusion (RRF, k = 60).
pub fn hybrid_retrieve(
    db: &Database,
    graph: &GraphEngine,
    user_id: &str,
    query: &str,
    max_nodes: usize,
) -> RetrievedContext {
    let mut rrf_scores: HashMap<String, f64> = HashMap::new();
    let k = 60.0;

    // Leg 1: FTS5 lexical search on nodes
    let fts_nodes = repo::search_nodes_fts(db, user_id, query, max_nodes).unwrap_or_default();
    let mut seed_ids: Vec<String> = Vec::new();
    for (rank, (nid, _bm25)) in fts_nodes.iter().enumerate() {
        *rrf_scores.entry(nid.clone()).or_insert(0.0) += 1.0 / (k + (rank as f64) + 1.0);
        if seed_ids.len() < 6 {
            seed_ids.push(nid.clone());
        }
    }

    // Fallback seed selection if FTS found nothing (top-confidence rooms)
    if seed_ids.is_empty() {
        let top_rooms = graph.get_nodes(user_id, None, Some("room"), None);
        for n in top_rooms.into_iter().take(6) {
            seed_ids.push(n.id);
        }
    }

    // Leg 2: Weighted spreading activation over petgraph
    let activated = graph.spreading_activation(user_id, &seed_ids, 2, 0.65);
    for (rank, (nid, _act)) in activated.iter().take(max_nodes * 2).enumerate() {
        *rrf_scores.entry(nid.clone()).or_insert(0.0) += 1.0 / (k + (rank as f64) + 1.0);
    }

    // Leg 3: FTS5 BM25 on verbatim Drawers
    let drawer_hits = repo::search_drawers_fts(db, user_id, query, 5).unwrap_or_default();

    let mut ranked_ids: Vec<(String, f64)> = rrf_scores.into_iter().collect();
    ranked_ids.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let selected_ids: Vec<String> = ranked_ids.into_iter().take(max_nodes).map(|(id, _)| id).collect();

    let node_map = graph.get_node_map(user_id);
    let mut selected_nodes = Vec::new();
    let mut by_domain: HashMap<String, Vec<&GraphNode>> = HashMap::new();
    for nid in &selected_ids {
        if let Some(node) = node_map.get(nid) {
            if node.node_type == "tunnel" {
                continue;
            }
            selected_nodes.push(node.clone());
            by_domain.entry(node.domain.clone()).or_default().push(node);
        }
    }

    let mut parts = Vec::new();
    for (domain, nodes) in &by_domain {
        let mut lines = vec![format!("{}:", domain.to_uppercase())];
        for n in nodes.iter().take(6) {
            if n.description.is_empty() {
                lines.push(format!("  - {} ({:.0}%)", n.label, n.confidence * 100.0));
            } else {
                lines.push(format!(
                    "  - {}: {} ({:.0}%)",
                    n.label,
                    n.description,
                    n.confidence * 100.0
                ));
            }
        }
        parts.push(lines.join("\n"));
    }

    let selected_set: HashSet<&str> = selected_ids.iter().map(|s| s.as_str()).collect();
    let edges = graph.get_edges(user_id, None, None, None);
    let mut conn_lines = Vec::new();
    for e in edges {
        if selected_set.contains(e.source.as_str())
            && selected_set.contains(e.target.as_str())
            && e.edge_type != "hierarchy"
            && e.weight >= 0.35
        {
            let src = node_map.get(&e.source).map(|n| n.label.as_str()).unwrap_or(&e.source);
            let tgt = node_map.get(&e.target).map(|n| n.label.as_str()).unwrap_or(&e.target);
            conn_lines.push(format!("  {src} --[{}]--> {tgt} ({:.0}%)", e.relation, e.weight * 100.0));
            if conn_lines.len() >= 18 {
                break;
            }
        }
    }
    if !conn_lines.is_empty() {
        parts.push(format!("CONNECTIONS:\n{}", conn_lines.join("\n")));
    }

    if !drawer_hits.is_empty() {
        let mut excerpt_lines = vec!["SOURCE EXCERPTS:".to_string()];
        for h in &drawer_hits {
            excerpt_lines.push(format!("  [{} | {}]: {}", h.filename, h.domain, h.snippet.trim()));
        }
        parts.push(excerpt_lines.join("\n"));
    }

    let mut citations = Vec::new();
    for h in drawer_hits.iter().take(3) {
        citations.push(Citation {
            id: h.file_id.clone(),
            label: h.filename.clone(),
            icon: "description".into(),
            kind: "drawer".into(),
        });
    }
    for n in selected_nodes.iter().filter(|n| n.node_type == "room").take(3) {
        citations.push(Citation {
            id: n.id.clone(),
            label: n.label.clone(),
            icon: "hub".into(),
            kind: "node".into(),
        });
    }

    let context_text = if parts.is_empty() {
        "No matching records found yet. Ask the user to upload notes or documents to grow their brain.".into()
    } else {
        parts.join("\n\n")
    };

    RetrievedContext {
        context_text,
        node_ids: selected_ids,
        citations,
        nodes: selected_nodes,
        drawer_hits,
    }
}
