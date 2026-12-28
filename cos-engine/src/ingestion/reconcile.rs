use crate::db::models::ExtractedFact;
use crate::db::{repo, Database};
use crate::graph::GraphEngine;

/// Functional/singular relations where a given entity should have one current truth at a time.
/// Shared between ingestion-time reconciliation and metabolism lint passes.
pub const SINGULAR_RELATIONS: &[&str] = &[
    "HAS_VALUE",
    "HAS_STATUS",
    "HAS_DEADLINE",
    "TARGETS_REVENUE",
    "ACCOUNT_BALANCE",
    "HAS_AMOUNT",
];

pub fn is_singular_relation(relation: &str) -> bool {
    SINGULAR_RELATIONS.contains(&relation)
}

#[derive(Debug, Clone)]
pub enum ReconcileAction {
    /// Brand-new fact: insert fact and edge.
    Add,
    /// Exact same active fact already exists: reinforce confidence & refresh last_verified.
    Noop { existing_fact_id: String, new_confidence: f64 },
    /// Singular fact changed value: invalidate old fact(s) & edge(s), insert new, emit evolution event.
    Update { invalidated: Vec<SupersededEvent> },
}

#[derive(Debug, Clone)]
pub struct SupersededEvent {
    pub fact_id: String,
    pub head: String,
    pub relation: String,
    pub old_tail: String,
    pub new_tail: String,
    pub head_node_id: Option<String>,
    pub old_tail_node_id: Option<String>,
    pub domain: String,
}

/// Decide ADD / NOOP / UPDATE for an incoming triple against the user's current active facts.
pub fn decide(
    active_facts: &[ExtractedFact],
    head: &str,
    relation: &str,
    tail: &str,
    new_confidence: f64,
    domain: &str,
) -> ReconcileAction {
    let head_l = head.trim().to_lowercase();
    let tail_l = tail.trim().to_lowercase();

    // 1. Exact active match -> NOOP (reinforce)
    if let Some(existing) = active_facts.iter().find(|f| {
        f.head_entity.to_lowercase() == head_l
            && f.relation == relation
            && f.tail_entity.to_lowercase() == tail_l
    }) {
        return ReconcileAction::Noop {
            existing_fact_id: existing.id.clone(),
            new_confidence: existing.confidence.max(new_confidence),
        };
    }

    // 2. Singular relation with a different active tail -> UPDATE (invalidate old)
    if is_singular_relation(relation) {
        let mut invalidated = Vec::new();
        for f in active_facts {
            if f.head_entity.to_lowercase() == head_l
                && f.relation == relation
                && f.tail_entity.to_lowercase() != tail_l
            {
                invalidated.push(SupersededEvent {
                    fact_id: f.id.clone(),
                    head: head.to_string(),
                    relation: relation.to_string(),
                    old_tail: f.tail_entity.clone(),
                    new_tail: tail.to_string(),
                    head_node_id: f.head_node_id.clone(),
                    old_tail_node_id: f.tail_node_id.clone(),
                    domain: domain.to_string(),
                });
            }
        }
        if !invalidated.is_empty() {
            return ReconcileAction::Update { invalidated };
        }
    }

    ReconcileAction::Add
}

/// Apply invalidation for superseded facts/edges atomically across SQLite and in-memory petgraph.
pub fn apply_invalidation(
    db: &Database,
    graph: &GraphEngine,
    user_id: &str,
    events: &[SupersededEvent],
    now: &str,
) {
    for ev in events {
        let _ = repo::invalidate_fact(db, &ev.fact_id, now);
        if let (Some(src), Some(tgt)) = (&ev.head_node_id, &ev.old_tail_node_id) {
            let _ = graph.invalidate_edge(user_id, src, tgt, &ev.relation, now);
        }
    }
}
