use petgraph::Direction;
use petgraph::visit::EdgeRef;
use std::collections::{HashMap, HashSet};

use crate::graph::GraphStore;

/// Weighted undirected spreading activation over petgraph.
pub fn compute_spreading_activation(
    store: &GraphStore,
    user_id: &str,
    seed_ids: &[String],
    max_depth: usize,
    decay: f64,
) -> Vec<(String, f64)> {
    let mut scores: HashMap<String, f64> = HashMap::new();
    let mut frontier: Vec<String> = Vec::new();

    for sid in seed_ids {
        if let Some(&idx) = store.node_index.get(sid) {
            if store.graph[idx].user_id == user_id && !scores.contains_key(sid) {
                scores.insert(sid.clone(), 1.0);
                frontier.push(sid.clone());
            }
        }
    }

    if frontier.is_empty() {
        return vec![];
    }

    let mut current_decay = 1.0;
    for _ in 0..max_depth {
        current_decay *= decay;
        let mut next_frontier = Vec::new();
        let mut visited_this_hop = HashSet::new();

        for node_id in &frontier {
            let Some(&idx) = store.node_index.get(node_id) else {
                continue;
            };
            let parent_score = *scores.get(node_id).unwrap_or(&0.0);

            for dir in [Direction::Outgoing, Direction::Incoming] {
                for edge in store.graph.edges_directed(idx, dir) {
                    let nb_idx = if dir == Direction::Outgoing {
                        edge.target()
                    } else {
                        edge.source()
                    };
                    let nb = &store.graph[nb_idx];
                    if nb.user_id != user_id {
                        continue;
                    }
                    let contribution = parent_score * edge.weight().weight.clamp(0.05, 1.0) * current_decay;
                    let entry = scores.entry(nb.id.clone()).or_insert_with(|| {
                        if visited_this_hop.insert(nb.id.clone()) {
                            next_frontier.push(nb.id.clone());
                        }
                        0.0
                    });
                    *entry += contribution;
                }
            }
        }

        if next_frontier.is_empty() {
            break;
        }
        frontier = next_frontier;
    }

    let mut ranked: Vec<(String, f64)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    ranked
}
