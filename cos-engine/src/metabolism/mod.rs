use chrono::{DateTime, Utc};
use serde_json::json;
use std::collections::HashMap;
use std::time::Instant;

use crate::db::models::{MetabolismResult, ALL_DOMAINS};
use crate::db::repo;
use crate::state::AppState;

/// Run a self-healing metabolism pass and keep BOTH SQLite facts AND in-memory petgraph in sync.
pub async fn run_pass(state: &AppState, user_id: &str, pass_type: &str) -> Result<MetabolismResult, String> {
    let started = Instant::now();
    let kappa_before = state.graph.coherence(user_id).kappa;

    let (nodes_checked, facts_updated, issues_found, tunnels_found, details) = match pass_type {
        "lint" => lint_pass(state, user_id),
        "decay" => decay_pass(state, user_id),
        "resurface" => resurface_pass(state, user_id),
        "horizon" => horizon_pass(state, user_id),
        "red_team" => red_team_pass(state, user_id).await,
        other => return Err(format!("Unknown pass type: {other}")),
    };

    let kappa_after = state.graph.coherence(user_id).kappa;
    let delta_kappa = ((kappa_after - kappa_before) * 10_000.0).round() / 10_000.0;

    let result = MetabolismResult {
        pass_type: pass_type.to_string(),
        kappa_before,
        kappa_after,
        delta_kappa,
        nodes_checked,
        facts_updated,
        issues_found,
        tunnels_found,
        duration_ms: started.elapsed().as_millis() as u64,
        details,
    };
    let _ = repo::log_metabolism_pass(&state.db, user_id, &result);
    Ok(result)
}

/// Lint: detect contradictory facts on functional/singular relations (same head+relation, different tails)
/// and invalidate weaker ones. Skips many-to-many relations like RELATED_TO or WORKS_WITH.
fn lint_pass(state: &AppState, user_id: &str) -> (usize, usize, usize, usize, serde_json::Value) {
    let singular_rels = [
        "HAS_VALUE",
        "HAS_STATUS",
        "HAS_DEADLINE",
        "TARGETS_REVENUE",
        "ACCOUNT_BALANCE",
        "HAS_AMOUNT",
    ];
    let facts = repo::list_active_facts(&state.db, user_id).unwrap_or_default();
    let mut groups: HashMap<String, Vec<_>> = HashMap::new();
    for f in &facts {
        if !singular_rels.contains(&f.relation.as_str()) {
            continue;
        }
        let key = format!("{}|{}", f.head_entity.to_lowercase(), f.relation);
        groups.entry(key).or_default().push(f);
    }

    let now = repo::now_iso();
    let mut updated = 0usize;
    let mut issues = Vec::new();
    for (key, mut group) in groups {
        if group.len() < 2 {
            continue;
        }
        let unique_tails: std::collections::HashSet<String> =
            group.iter().map(|f| f.tail_entity.to_lowercase()).collect();
        if unique_tails.len() <= 1 {
            continue;
        }
        group.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let winner = group[0];
        for loser in &group[1..] {
            let new_conf = (loser.confidence * 0.7).max(0.1);
            if repo::update_fact_confidence(&state.db, &loser.id, new_conf, true, Some(&now)).is_ok() {
                updated += 1;
            }
            if let Some(ref nid) = loser.tail_node_id {
                let _ = state.graph.update_node_confidence(nid, new_conf);
            }
        }
        issues.push(json!({
            "type": "contradiction",
            "key": key,
            "kept": winner.tail_entity,
            "values": unique_tails,
        }));
    }

    (facts.len(), updated, issues.len(), 0, json!({ "issues": issues.into_iter().take(10).collect::<Vec<_>>() }))
}

/// Decay: gently reduce confidence of unverified temporal facts older than 30 days.
fn decay_pass(state: &AppState, user_id: &str) -> (usize, usize, usize, usize, serde_json::Value) {
    let facts = repo::list_active_facts(&state.db, user_id).unwrap_or_default();
    let now = Utc::now();
    let mut updated = 0usize;
    let mut stale = 0usize;

    for f in &facts {
        if f.is_atemporal {
            continue;
        }
        let Ok(last) = DateTime::parse_from_rfc3339(&f.last_verified) else {
            continue;
        };
        let age_days = (now - last.with_timezone(&Utc)).num_days();
        if age_days <= 30 {
            continue;
        }
        let decay = state.config.confidence_decay_rate * ((age_days - 30) as f64) * 0.1;
        let new_conf = (f.confidence - decay).max(0.05);
        let mark_stale = new_conf < 0.15;
        if repo::update_fact_confidence(&state.db, &f.id, new_conf, mark_stale, None).is_ok() {
            updated += 1;
            if mark_stale {
                stale += 1;
            }
        }
    }

    (facts.len(), updated, stale, 0, json!({ "stale_flagged": stale }))
}

/// Resurface: identify aging facts needing re-validation.
fn resurface_pass(state: &AppState, user_id: &str) -> (usize, usize, usize, usize, serde_json::Value) {
    let facts = repo::list_active_facts(&state.db, user_id).unwrap_or_default();
    let now = Utc::now();
    let mut candidates = Vec::new();
    for f in &facts {
        if f.is_atemporal {
            continue;
        }
        if let Ok(last) = DateTime::parse_from_rfc3339(&f.last_verified) {
            let age_days = (now - last.with_timezone(&Utc)).num_days();
            if age_days >= 45 && f.confidence > 0.4 {
                candidates.push(json!({
                    "head": f.head_entity,
                    "relation": f.relation,
                    "tail": f.tail_entity,
                    "days_since_verified": age_days,
                }));
            }
        }
    }
    (facts.len(), 0, candidates.len(), 0, json!({ "resurfaced": candidates.into_iter().take(15).collect::<Vec<_>>() }))
}

/// Horizon: identify sparse life domains and knowledge gaps.
fn horizon_pass(state: &AppState, user_id: &str) -> (usize, usize, usize, usize, serde_json::Value) {
    let nodes = state.graph.get_nodes(user_id, None, Some("room"), None);
    let mut counts: HashMap<String, usize> = HashMap::new();
    for n in &nodes {
        *counts.entry(n.domain.clone()).or_insert(0) += 1;
    }
    let mut suggestions = Vec::new();
    for &dom in ALL_DOMAINS {
        if counts.get(dom).copied().unwrap_or(0) < 3 {
            suggestions.push(json!({
                "type": "gap",
                "domain": dom,
                "message": format!("Your {dom} domain is sparse. Add notes or documents here to deepen connections."),
            }));
        }
    }
    (nodes.len(), 0, suggestions.len(), 0, json!({ "suggestions": suggestions }))
}

/// Red-team: challenge overconfident claims using the unified LLM router (safe no-op offline).
async fn red_team_pass(state: &AppState, user_id: &str) -> (usize, usize, usize, usize, serde_json::Value) {
    let facts: Vec<_> = repo::list_active_facts(&state.db, user_id)
        .unwrap_or_default()
        .into_iter()
        .filter(|f| f.confidence >= 0.85)
        .take(20)
        .collect();
    if facts.is_empty() || !state.llm.available() {
        return (facts.len(), 0, 0, 0, json!({ "note": "No high-confidence facts or LLM offline" }));
    }

    let list_text = facts
        .iter()
        .enumerate()
        .map(|(i, f)| format!("[{i}] {} {} {} ({:.0}%)", f.head_entity, f.relation, f.tail_entity, f.confidence * 100.0))
        .collect::<Vec<_>>()
        .join("\n");

    let prompt = format!(
        "Audit these personal knowledge graph claims for staleness or overconfidence.\n{list_text}\n\
         Respond ONLY with JSON array: [{{\"fact_index\": 0, \"issue\": \"...\", \"severity\": \"low|medium|high\"}}]"
    );

    let mut updated = 0usize;
    let mut issues = Vec::new();
    if let Some(val) = state.llm.complete_json("You are a rigorous knowledge auditor.", &prompt, Some(600)).await {
        if let Some(arr) = val.as_array() {
            for item in arr {
                if let Some(idx) = item["fact_index"].as_u64().map(|x| x as usize) {
                    if let Some(fact) = facts.get(idx) {
                        let sev = item["severity"].as_str().unwrap_or("low");
                        let drop = match sev {
                            "high" => 0.20,
                            "medium" => 0.10,
                            _ => 0.05,
                        };
                        let new_conf = (fact.confidence - drop).max(0.2);
                        let _ = repo::update_fact_confidence(&state.db, &fact.id, new_conf, false, None);
                        updated += 1;
                        issues.push(item.clone());
                    }
                }
            }
        }
    }
    (facts.len(), updated, issues.len(), 0, json!({ "issues": issues }))
}
