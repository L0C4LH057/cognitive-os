use chrono::{Duration, Utc};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

use crate::db::models::TunnelInfo;
use crate::db::repo;
use crate::state::AppState;

/// Generate meaningful Life Mirror insights AND persist every one to SQLite.
/// Fixes the critical Python bug where insights were generated and silently discarded!
/// Uses the unified LLMRouter when available, or clean deterministic synthesis in zero-LLM mode.
pub async fn generate_and_persist_insights(
    state: &AppState,
    user_id: &str,
    new_node_ids: &[String],
    domain: &str,
    source_file_id: &str,
    tunnels: &[TunnelInfo],
) -> usize {
    let mut created = 0usize;
    let node_map = state.graph.get_node_map(user_id);
    let src_files = vec![source_file_id.to_string()];

    // 1. Tunnel insights (cross-domain bridges discovered by NPMI)
    for t in tunnels.iter().take(2) {
        let title = format!("Bridge: {} ↔ {}", t.source_label, t.target_label);
        let body = if state.llm.available() {
            let prompt = format!(
                "Write ONE warm, insightful 2-sentence observation explaining why this cross-domain link matters.\n\
                 - \"{}\" ({})\n- \"{}\" ({})\nStrength: {:.0}% across {} shared document(s). Plain text only.",
                t.source_label, t.source_domain, t.target_label, t.target_domain, t.mutual_information * 100.0, t.shared_sources
            );
            state
                .llm
                .complete("You are COS, a personal intelligence advisor.", &prompt, &[], Some(180))
                .await
                .unwrap_or_else(|_| default_tunnel_body(t))
        } else {
            default_tunnel_body(t)
        };
        if repo::insert_insight(
            &state.db,
            user_id,
            "connection",
            &title,
            &body,
            Some(&t.source_domain),
            Some(&t.target_domain),
            &[t.source_id.clone(), t.target_id.clone()],
            &src_files,
            t.mutual_information,
        )
        .is_ok()
        {
            created += 1;
        }
    }

    // 2. Pattern insight: concepts recurring across 2+ distinct domains
    let mut label_domains: HashMap<String, HashSet<String>> = HashMap::new();
    let mut label_nodes: HashMap<String, Vec<String>> = HashMap::new();
    for n in node_map.values() {
        if n.node_type == "room" && n.label.len() >= 4 {
            let k = n.label.to_lowercase();
            label_domains.entry(k.clone()).or_default().insert(n.domain.clone());
            label_nodes.entry(k).or_default().push(n.id.clone());
        }
    }
    if let Some((label, doms)) = label_domains.iter().find(|(_, d)| d.len() >= 2) {
        let mut dom_list: Vec<String> = doms.iter().cloned().collect();
        dom_list.sort();
        let title = format!("Recurring theme: '{label}' spans {} domains", dom_list.len());
        let body = format!(
            "'{label}' now appears across {}. Themes that echo across multiple life domains usually represent core leverage points or hidden priorities.",
            dom_list.join(", ")
        );
        let nids = label_nodes.get(label).cloned().unwrap_or_default();
        if repo::insert_insight(
            &state.db,
            user_id,
            "pattern",
            &title,
            &body,
            dom_list.first().map(|s| s.as_str()),
            dom_list.get(1).map(|s| s.as_str()),
            &nids,
            &src_files,
            0.76,
        )
        .is_ok()
        {
            created += 1;
        }
    }

    // 3. Ingestion synthesis insight so the Life Mirror is never empty after uploading
    if created == 0 && !new_node_ids.is_empty() {
        let top_labels: Vec<String> = new_node_ids
            .iter()
            .filter_map(|id| node_map.get(id).map(|n| n.label.clone()))
            .take(4)
            .collect();
        if !top_labels.is_empty() {
            let title = format!("New {domain} memory compiled");
            let body = format!(
                "Added {} connected concept(s) to your {} wing, anchored around {}.",
                new_node_ids.len(),
                domain,
                top_labels.join(", ")
            );
            if repo::insert_insight(
                &state.db,
                user_id,
                "evolution",
                &title,
                &body,
                Some(domain),
                None,
                &new_node_ids[..new_node_ids.len().min(6)],
                &src_files,
                0.72,
            )
            .is_ok()
            {
                created += 1;
            }
        }
    }

    created
}

fn default_tunnel_body(t: &TunnelInfo) -> String {
    format!(
        "\"{}\" in {} repeatedly connects to \"{}\" in {} ({:.0}% NPMI strength across {} source(s)). Worth exploring how shifts in one ripple into the other.",
        t.source_label,
        t.source_domain,
        t.target_label,
        t.target_domain,
        t.mutual_information * 100.0,
        t.shared_sources
    )
}

pub async fn build_weekly_digest(state: &AppState, user_id: &str) -> Value {
    let stats = state.graph.stats(user_id);
    let coherence = state.graph.coherence(user_id);
    let week_ago = (Utc::now() - Duration::days(7)).to_rfc3339();
    let all_nodes = state.graph.get_nodes(user_id, None, Some("room"), None);
    let new_nodes: Vec<_> = all_nodes.iter().filter(|n| n.born_at >= week_ago).collect();

    let mut active_domains: HashSet<String> = HashSet::new();
    for n in &new_nodes {
        active_domains.insert(n.domain.clone());
    }
    let mut domains_sorted: Vec<String> = active_domains.into_iter().collect();
    domains_sorted.sort();

    let headline = if new_nodes.is_empty() {
        format!(
            "Your cognitive graph holds {} nodes and {} connections.",
            stats.nodes, stats.edges
        )
    } else {
        format!(
            "{} new concepts synthesized across {} domain(s).",
            new_nodes.len(),
            domains_sorted.len()
        )
    };

    let summary = if state.llm.available() && !new_nodes.is_empty() {
        let prompt = format!(
            "Write ONE warm sentence (max 22 words) summarizing a user's week: {} new nodes, domains {:?}, {} total nodes, {} tunnels, coherence {:.0}%.",
            new_nodes.len(), domains_sorted, stats.nodes, stats.tunnels, coherence.kappa * 100.0
        );
        state
            .llm
            .complete("You are COS.", &prompt, &[], Some(80))
            .await
            .unwrap_or_else(|_| headline.clone())
    } else {
        format!(
            "Coherence is {:.0}% with {} cross-domain tunnel(s) bridging your knowledge.",
            coherence.kappa * 100.0,
            stats.tunnels
        )
    };

    json!({
        "headline": headline,
        "summary": summary,
        "new_nodes": new_nodes.len(),
        "new_tunnels": stats.tunnels,
        "domains_active": domains_sorted,
        "total_nodes": stats.nodes,
        "total_connections": stats.edges,
        "total_tunnels": stats.tunnels,
        "kappa": coherence.kappa,
    })
}
