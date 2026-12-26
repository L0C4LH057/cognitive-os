use std::collections::BTreeMap;

use crate::graph::GraphEngine;

/// Build the ultra-compressed AAAK wake-up prompt (< ~200 tokens).
/// Format: `BRAIN[22n,28e,3t] | GOA:AI business,CyberNexus | FIN:Client revenue`
pub fn build_aaak_prompt(graph: &GraphEngine, user_id: &str, token_target: usize) -> String {
    let stats = graph.stats(user_id);
    let nodes = graph.get_nodes(user_id, None, Some("room"), None);

    let mut by_domain: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in nodes.into_iter().take(24) {
        let entry = by_domain.entry(n.domain).or_default();
        if entry.len() < 4 {
            entry.push(n.label);
        }
    }

    let mut parts = vec![format!("BRAIN[{}n,{}e,{}t]", stats.nodes, stats.edges, stats.tunnels)];
    for (dom, labels) in by_domain {
        let tag: String = dom.to_uppercase().chars().take(3).collect();
        parts.push(format!("{tag}:{}", labels.join(",")));
    }

    let char_budget = token_target.saturating_mul(4);
    let joined = parts.join(" | ");
    if joined.len() <= char_budget {
        joined
    } else {
        joined.chars().take(char_budget).collect()
    }
}
