pub mod activation;
pub mod metrics;
pub mod tunnels;

use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeRef;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, RwLock};

use crate::db::models::*;
use crate::db::{repo, Database};
use crate::error::AppResult;

#[derive(Default)]
pub struct GraphStore {
    pub graph: DiGraph<GraphNode, GraphEdge>,
    pub node_index: HashMap<String, NodeIndex>,
}

impl GraphStore {
    fn upsert_node_mem(&mut self, node: GraphNode) {
        if let Some(&idx) = self.node_index.get(&node.id) {
            self.graph[idx] = node;
        } else {
            let id = node.id.clone();
            let idx = self.graph.add_node(node);
            self.node_index.insert(id, idx);
        }
    }

    fn upsert_edge_mem(&mut self, user_id: &str, edge: GraphEdge) {
        let Some(&src_idx) = self.node_index.get(&edge.source) else {
            return;
        };
        let Some(&tgt_idx) = self.node_index.get(&edge.target) else {
            return;
        };
        if self.graph[src_idx].user_id != user_id || self.graph[tgt_idx].user_id != user_id {
            return;
        }
        // Update existing edge with same relation if present
        let existing_edge_id = self
            .graph
            .edges_connecting(src_idx, tgt_idx)
            .find(|e| e.weight().relation == edge.relation)
            .map(|e| e.id());

        if let Some(eid) = existing_edge_id {
            let existing = &mut self.graph[eid];
            existing.weight = (existing.weight + edge.weight) / 2.0;
            existing.co_occur += 1;
            existing.valid_until = edge.valid_until;
            existing.ingested_at = edge.ingested_at;
        } else {
            self.graph.add_edge(src_idx, tgt_idx, edge);
        }
    }
}

#[derive(Clone)]
pub struct GraphEngine {
    db: Database,
    store: Arc<RwLock<GraphStore>>,
}

impl GraphEngine {
    /// Hydrate the in-memory petgraph index from SQLite (single source of truth).
    pub fn hydrate(db: Database) -> AppResult<Self> {
        let mut store = GraphStore::default();
        let nodes = repo::load_all_nodes(&db, None)?;
        for node in nodes {
            store.upsert_node_mem(node);
        }
        let edges = repo::load_all_edges(&db, None)?;
        for (user_id, edge) in edges {
            store.upsert_edge_mem(&user_id, edge);
        }
        tracing::info!(
            nodes = store.graph.node_count(),
            edges = store.graph.edge_count(),
            "hydrated petgraph from SQLite"
        );
        Ok(Self {
            db,
            store: Arc::new(RwLock::new(store)),
        })
    }

    pub fn upsert_node(&self, node: &GraphNode) -> AppResult<GraphNode> {
        let merged = repo::upsert_node(&self.db, node)?;
        let mut store = self.store.write().expect("graph write lock poisoned");
        store.upsert_node_mem(merged.clone());
        Ok(merged)
    }

    pub fn upsert_edge(&self, user_id: &str, edge: &GraphEdge) -> AppResult<()> {
        repo::upsert_edge(&self.db, user_id, edge)?;
        let mut store = self.store.write().expect("graph write lock poisoned");
        store.upsert_edge_mem(user_id, edge.clone());
        Ok(())
    }

    /// Close a superseded edge's validity window in both SQLite and in-memory petgraph.
    pub fn invalidate_edge(
        &self,
        user_id: &str,
        source_id: &str,
        target_id: &str,
        relation: &str,
        valid_until: &str,
    ) -> AppResult<()> {
        repo::invalidate_edge(&self.db, user_id, source_id, target_id, relation, valid_until)?;
        let mut store = self.store.write().expect("graph write lock poisoned");
        if let (Some(&src_idx), Some(&tgt_idx)) = (store.node_index.get(source_id), store.node_index.get(target_id)) {
            if let Some(eid) = store
                .graph
                .edges_connecting(src_idx, tgt_idx)
                .find(|e| e.weight().relation == relation)
                .map(|e| e.id())
            {
                store.graph[eid].valid_until = Some(valid_until.to_string());
            }
        }
        Ok(())
    }

    pub fn update_node_confidence(&self, node_id: &str, new_confidence: f64) -> AppResult<()> {
        repo::update_node_confidence(&self.db, node_id, new_confidence)?;
        let mut store = self.store.write().expect("graph write lock poisoned");
        if let Some(&idx) = store.node_index.get(node_id) {
            store.graph[idx].confidence = new_confidence;
            store.graph[idx].updated_at = repo::now_iso();
        }
        Ok(())
    }

    pub fn ensure_wing_node(&self, user_id: &str, domain: &str) -> AppResult<()> {
        let now = repo::now_iso();
        let wing_id = format!("{user_id}:{domain}");
        let label = format!(
            "{}{}",
            domain.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(),
            &domain[domain.chars().next().map(|c| c.len_utf8()).unwrap_or(0)..]
        );
        self.upsert_node(&GraphNode {
            id: wing_id,
            user_id: user_id.to_string(),
            label,
            node_type: "wing".to_string(),
            domain: domain.to_string(),
            description: domain_description(domain).to_string(),
            confidence: 1.0,
            source_ids: vec![],
            fact_count: 0,
            born_at: now.clone(),
            updated_at: now,
        })?;
        Ok(())
    }

    pub fn get_nodes(
        &self,
        user_id: &str,
        domain: Option<&str>,
        node_type: Option<&str>,
        born_before: Option<&str>,
    ) -> Vec<GraphNode> {
        let store = self.store.read().expect("graph read lock poisoned");
        let mut nodes: Vec<GraphNode> = store
            .graph
            .node_weights()
            .filter(|n| n.user_id == user_id)
            .filter(|n| domain.is_none_or(|d| n.domain == d))
            .filter(|n| node_type.is_none_or(|t| n.node_type == t))
            .filter(|n| born_before.is_none_or(|b| n.born_at.as_str() <= b))
            .cloned()
            .collect();
        nodes.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));
        nodes
    }

    pub fn get_edges(
        &self,
        user_id: &str,
        node_id: Option<&str>,
        edge_type: Option<&str>,
        born_before: Option<&str>,
    ) -> Vec<GraphEdge> {
        let store = self.store.read().expect("graph read lock poisoned");
        let mut edges = Vec::new();
        for e in store.graph.edge_references() {
            let src = &store.graph[e.source()];
            let tgt = &store.graph[e.target()];
            if src.user_id != user_id || tgt.user_id != user_id {
                continue;
            }
            if let Some(nid) = node_id {
                if src.id != nid && tgt.id != nid {
                    continue;
                }
            }
            let w = e.weight();
            if edge_type.is_some_and(|t| w.edge_type != t) {
                continue;
            }
            if born_before.is_some_and(|b| w.valid_from.as_str() > b) {
                continue;
            }
            edges.push(w.clone());
        }
        edges
    }

    pub fn get_node_map(&self, user_id: &str) -> HashMap<String, GraphNode> {
        let store = self.store.read().expect("graph read lock poisoned");
        store
            .graph
            .node_weights()
            .filter(|n| n.user_id == user_id)
            .map(|n| (n.id.clone(), n.clone()))
            .collect()
    }

    pub fn stats(&self, user_id: &str) -> GraphStats {
        let store = self.store.read().expect("graph read lock poisoned");
        let mut nodes = 0usize;
        let mut tunnels = 0usize;
        for n in store.graph.node_weights() {
            if n.user_id == user_id {
                nodes += 1;
                if n.node_type == "tunnel" {
                    tunnels += 1;
                }
            }
        }
        let edges = store
            .graph
            .edge_references()
            .filter(|e| {
                store.graph[e.source()].user_id == user_id
                    && store.graph[e.target()].user_id == user_id
            })
            .count();
        GraphStats { nodes, edges, tunnels }
    }

    pub fn spreading_activation(
        &self,
        user_id: &str,
        seed_ids: &[String],
        max_depth: usize,
        decay: f64,
    ) -> Vec<(String, f64)> {
        let store = self.store.read().expect("graph read lock poisoned");
        activation::compute_spreading_activation(&store, user_id, seed_ids, max_depth, decay)
    }

    pub fn discover_tunnels(
        &self,
        user_id: &str,
        focus_node_ids: Option<&HashSet<String>>,
        threshold: f64,
    ) -> AppResult<Vec<TunnelInfo>> {
        let total_docs = repo::count_user_documents(&self.db, user_id)?;
        let store = self.store.read().expect("graph read lock poisoned");
        Ok(tunnels::discover_tunnels(
            &store,
            user_id,
            total_docs,
            focus_node_ids,
            threshold,
        ))
    }

    pub fn coherence(&self, user_id: &str) -> CoherenceMetrics {
        let store = self.store.read().expect("graph read lock poisoned");
        metrics::compute_coherence(&store, user_id)
    }

    pub fn timeline_frames(&self, user_id: &str) -> Vec<serde_json::Value> {
        let nodes = self.get_nodes(user_id, None, None, None);
        let mut monthly: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for n in nodes {
            if n.born_at.len() >= 7 {
                monthly
                    .entry(n.born_at[..7].to_string())
                    .or_default()
                    .push(n.id);
            }
        }
        let mut cumulative = Vec::new();
        monthly
            .into_iter()
            .map(|(month, new_ids)| {
                cumulative.extend(new_ids.iter().cloned());
                serde_json::json!({
                    "month": month,
                    "new_node_ids": new_ids,
                    "total_node_count": cumulative.len(),
                    "cumulative_node_ids": cumulative.clone(),
                })
            })
            .collect()
    }
}
