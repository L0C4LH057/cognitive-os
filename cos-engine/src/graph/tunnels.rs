use std::collections::{HashMap, HashSet};

use crate::db::models::TunnelInfo;
use crate::graph::GraphStore;

/// Discover cross-domain tunnels using true Normalized Pointwise Mutual Information (NPMI)
/// over the user's document corpus (fixes the broken MI formula in the Python backend).
///
/// When `focus_node_ids` is `Some`, only checks pairs involving newly touched nodes
/// instead of a full O(N^2) scan on every upload.
pub fn discover_tunnels(
    store: &GraphStore,
    user_id: &str,
    total_docs: usize,
    focus_node_ids: Option<&HashSet<String>>,
    threshold: f64,
) -> Vec<TunnelInfo> {
    let n_docs = total_docs.max(1) as f64;

    // Collect non-wing, non-tunnel nodes that actually cite at least 1 source document
    let nodes: Vec<(&str, &str, &str, HashSet<&str>)> = store
        .graph
        .node_weights()
        .filter(|n| {
            n.user_id == user_id
                && n.node_type == "room"
                && n.domain != "tunnel"
                && !n.source_ids.is_empty()
        })
        .map(|n| {
            let srcs: HashSet<&str> = n.source_ids.iter().map(|s| s.as_str()).collect();
            (n.id.as_str(), n.domain.as_str(), n.label.as_str(), srcs)
        })
        .collect();

    // Inverted index: source_id -> list of node indices (huge speedup over naive O(N^2)!)
    let mut by_source: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, (_, _, _, srcs)) in nodes.iter().enumerate() {
        for &src in srcs {
            by_source.entry(src).or_default().push(i);
        }
    }

    // Count shared sources only for pairs that actually co-occur in at least one document
    let mut pair_shared: HashMap<(usize, usize), usize> = HashMap::new();
    for idxs in by_source.values() {
        for a in 0..idxs.len() {
            for b in (a + 1)..idxs.len() {
                let (i, j) = if idxs[a] < idxs[b] {
                    (idxs[a], idxs[b])
                } else {
                    (idxs[b], idxs[a])
                };
                if nodes[i].1 == nodes[j].1 {
                    continue; // same domain — not a tunnel
                }
                if let Some(focus) = focus_node_ids {
                    if !focus.contains(nodes[i].0) && !focus.contains(nodes[j].0) {
                        continue;
                    }
                }
                *pair_shared.entry((i, j)).or_insert(0) += 1;
            }
        }
    }

    let mut tunnels = Vec::new();
    for ((i, j), shared) in pair_shared {
        let (id_a, dom_a, lbl_a, srcs_a) = &nodes[i];
        let (id_b, dom_b, lbl_b, srcs_b) = &nodes[j];

        // Compute NPMI in [-1, 1] and remap to [0, 1]
        // Use Laplace smoothing (+1 on denominator) so single-doc corpora still produce sensible scores
        let denom_n = (n_docs + 1.0).max((srcs_a.len().max(srcs_b.len()) as f64) + 1.0);
        let p_a = (srcs_a.len() as f64) / denom_n;
        let p_b = (srcs_b.len() as f64) / denom_n;
        let p_ab = (shared as f64) / denom_n;

        let score = if p_ab > 0.0 && p_ab < 1.0 && p_a > 0.0 && p_b > 0.0 {
            let pmi = (p_ab / (p_a * p_b)).log2();
            let h_ab = -p_ab.log2();
            let npmi = (pmi / h_ab.max(1e-6)).clamp(-1.0, 1.0);
            ((npmi + 1.0) / 2.0).clamp(0.0, 1.0)
        } else {
            0.0
        };

        if score >= threshold {
            tunnels.push(TunnelInfo {
                source_id: (*id_a).to_string(),
                source_domain: (*dom_a).to_string(),
                source_label: (*lbl_a).to_string(),
                target_id: (*id_b).to_string(),
                target_domain: (*dom_b).to_string(),
                target_label: (*lbl_b).to_string(),
                mutual_information: (score * 1000.0).round() / 1000.0,
                shared_sources: shared,
            });
        }
    }

    tunnels.sort_by(|a, b| {
        b.mutual_information
            .partial_cmp(&a.mutual_information)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    tunnels
}
