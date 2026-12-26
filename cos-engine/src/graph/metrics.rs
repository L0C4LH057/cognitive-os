use petgraph::visit::EdgeRef;
use std::collections::BTreeMap;

use crate::db::models::CoherenceMetrics;
use crate::graph::GraphStore;

/// Compute meaningful Cognitive Coherence (kappa in [0, 1]).
///
/// Fixes the inverted formula in the Python backend (where putting everything in 1 domain
/// produced kappa = 1.0!). True coherence balances:
///   - Domain balance (normalized Shannon entropy H / log2(k))
///   - Average edge confidence
///   - Cross-domain integration ratio (edges bridging distinct domains)
pub fn compute_coherence(store: &GraphStore, user_id: &str) -> CoherenceMetrics {
    let mut domain_distribution: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_nodes = 0usize;
    let mut conf_sum = 0.0f64;

    for n in store.graph.node_weights() {
        if n.user_id != user_id {
            continue;
        }
        total_nodes += 1;
        conf_sum += n.confidence;
        if n.domain != "tunnel" {
            *domain_distribution.entry(n.domain.clone()).or_insert(0) += 1;
        }
    }

    if total_nodes == 0 {
        return CoherenceMetrics {
            kappa: 0.0,
            dissipation: 0.0,
            total_nodes: 0,
            total_edges: 0,
            cross_domain_ratio: 0.0,
            avg_confidence: 0.0,
            semantic_entropy: 0.0,
            domain_distribution,
        };
    }

    let non_tunnel_total: usize = domain_distribution.values().sum();
    let mut h_sem = 0.0f64;
    if non_tunnel_total > 0 {
        for &count in domain_distribution.values() {
            let p = count as f64 / non_tunnel_total as f64;
            if p > 0.0 {
                h_sem -= p * p.log2();
            }
        }
    }
    let num_domains = domain_distribution.len().max(2) as f64;
    let balance = (h_sem / num_domains.log2()).clamp(0.0, 1.0);

    let mut total_edges = 0usize;
    let mut cross_domain_edges = 0usize;
    let mut low_conf_edges = 0usize;
    let mut edge_weight_sum = 0.0f64;

    for e in store.graph.edge_references() {
        let src = &store.graph[e.source()];
        let tgt = &store.graph[e.target()];
        if src.user_id != user_id || tgt.user_id != user_id {
            continue;
        }
        total_edges += 1;
        let w = e.weight().weight;
        edge_weight_sum += w;
        if w < 0.35 {
            low_conf_edges += 1;
        }
        if src.domain != tgt.domain {
            cross_domain_edges += 1;
        }
    }

    let avg_confidence = if total_edges > 0 {
        (0.5 * (conf_sum / total_nodes as f64) + 0.5 * (edge_weight_sum / total_edges as f64)).clamp(0.0, 1.0)
    } else {
        (conf_sum / total_nodes as f64).clamp(0.0, 1.0)
    };

    let cross_domain_ratio = if total_edges > 0 {
        cross_domain_edges as f64 / total_edges as f64
    } else {
        0.0
    };

    // Weighted coherence score: strong balance + reliable edges + healthy cross-domain integration
    let integration_bonus = (cross_domain_ratio * 2.0).clamp(0.0, 1.0);
    let kappa = (0.40 * balance + 0.35 * avg_confidence + 0.25 * integration_bonus).clamp(0.0, 1.0);

    let dissipation = if total_edges > 0 {
        low_conf_edges as f64 / total_edges as f64
    } else {
        0.0
    };

    CoherenceMetrics {
        kappa: round4(kappa),
        dissipation: round4(dissipation),
        total_nodes,
        total_edges,
        cross_domain_ratio: round4(cross_domain_ratio),
        avg_confidence: round4(avg_confidence),
        semantic_entropy: round4(h_sem),
        domain_distribution,
    }
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}
