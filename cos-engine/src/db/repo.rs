use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use std::collections::HashSet;
use uuid::Uuid;

use crate::db::models::*;
use crate::db::Database;
use crate::error::AppResult;

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub fn ensure_user(db: &Database, user_id: &str, email: &str) -> AppResult<UserRecord> {
    let now = now_iso();
    db.with_conn(|conn| {
        conn.execute(
            "INSERT OR IGNORE INTO users (id, email, display_name, timezone, active_domains, brain_age_days, onboarding_done, created_at)
             VALUES (?1, ?2, ?3, 'UTC', ?4, 0, 0, ?5)",
            params![
                user_id,
                email,
                email.split('@').next().unwrap_or("Explorer"),
                serde_json::to_string(ALL_DOMAINS).unwrap_or_else(|_| "[]".into()),
                now
            ],
        )?;
        conn.query_row(
            "SELECT id, email, display_name, timezone, active_domains, brain_age_days, onboarding_done FROM users WHERE id = ?1",
            params![user_id],
            |r| {
                let dom_json: String = r.get(4)?;
                Ok(UserRecord {
                    id: r.get(0)?,
                    email: r.get(1)?,
                    display_name: r.get(2)?,
                    timezone: r.get::<_, Option<String>>(3)?.unwrap_or_else(|| "UTC".into()),
                    active_domains: serde_json::from_str(&dom_json).unwrap_or_default(),
                    brain_age_days: r.get(5)?,
                    onboarding_done: r.get::<_, i64>(6)? != 0,
                })
            },
        )
    })
}

pub fn create_source_file(
    db: &Database,
    file_id: &str,
    user_id: &str,
    filename: &str,
    original_name: &str,
    file_type: &str,
    mime_type: &str,
    size_bytes: i64,
    storage_key: &str,
) -> AppResult<()> {
    let now = now_iso();
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO source_files (id, user_id, filename, original_name, file_type, mime_type, size_bytes, storage_key, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'queued', ?9)",
            params![file_id, user_id, filename, original_name, file_type, mime_type, size_bytes, storage_key, now],
        )?;
        Ok(())
    })
}

pub fn update_file_status(
    db: &Database,
    file_id: &str,
    status: &str,
    error: Option<&str>,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE source_files SET status = ?2, error_message = ?3 WHERE id = ?1",
            params![file_id, status, error],
        )?;
        Ok(())
    })
}

#[allow(clippy::too_many_arguments)]
pub fn finalize_source_file(
    db: &Database,
    file_id: &str,
    user_id: &str,
    original_name: &str,
    domain: &str,
    confidence: f64,
    preview: &str,
    full_text: &str,
    fact_count: i64,
    node_count: i64,
    edge_count: i64,
    tunnel_count: i64,
) -> AppResult<()> {
    let now = now_iso();
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE source_files SET
                domain = ?2,
                classification_confidence = ?3,
                status = 'done',
                extracted_text_preview = ?4,
                full_text = ?5,
                fact_count = ?6,
                node_count = ?7,
                edge_count = ?8,
                tunnel_count = ?9,
                processed_at = ?10
             WHERE id = ?1",
            params![
                file_id, domain, confidence, preview, full_text, fact_count, node_count, edge_count, tunnel_count, now
            ],
        )?;
        // Index verbatim Drawer in FTS5
        conn.execute("DELETE FROM drawers_fts WHERE file_id = ?1", params![file_id])?;
        conn.execute(
            "INSERT INTO drawers_fts (file_id, user_id, filename, domain, content) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![file_id, user_id, original_name, domain, full_text],
        )?;
        Ok(())
    })
}

pub fn get_source_file(db: &Database, file_id: &str, user_id: &str) -> AppResult<Option<SourceFileRecord>> {
    db.with_conn(|conn| {
        conn.query_row(
            "SELECT id, user_id, filename, original_name, file_type, mime_type, size_bytes, storage_key,
                    domain, classification_confidence, status, error_message, fact_count, node_count,
                    edge_count, tunnel_count, extracted_text_preview, created_at, processed_at
             FROM source_files WHERE id = ?1 AND user_id = ?2",
            params![file_id, user_id],
            map_source_file,
        )
        .optional()
    })
}

pub fn list_source_files(db: &Database, user_id: &str, limit: usize) -> AppResult<Vec<SourceFileRecord>> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, user_id, filename, original_name, file_type, mime_type, size_bytes, storage_key,
                    domain, classification_confidence, status, error_message, fact_count, node_count,
                    edge_count, tunnel_count, extracted_text_preview, created_at, processed_at
             FROM source_files WHERE user_id = ?1 ORDER BY created_at DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![user_id, limit as i64], map_source_file)?;
        rows.collect()
    })
}

fn map_source_file(r: &rusqlite::Row<'_>) -> rusqlite::Result<SourceFileRecord> {
    Ok(SourceFileRecord {
        id: r.get(0)?,
        user_id: r.get(1)?,
        filename: r.get(2)?,
        original_name: r.get(3)?,
        file_type: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
        mime_type: r.get::<_, Option<String>>(5)?.unwrap_or_default(),
        size_bytes: r.get(6)?,
        storage_key: r.get(7)?,
        domain: r.get(8)?,
        classification_confidence: r.get(9)?,
        status: r.get(10)?,
        error_message: r.get(11)?,
        fact_count: r.get(12)?,
        node_count: r.get(13)?,
        edge_count: r.get(14)?,
        tunnel_count: r.get(15)?,
        extracted_text_preview: r.get(16)?,
        created_at: r.get(17)?,
        processed_at: r.get(18)?,
    })
}

pub fn count_user_documents(db: &Database, user_id: &str) -> AppResult<usize> {
    db.with_conn(|conn| {
        let c: i64 = conn.query_row(
            "SELECT COUNT(*) FROM source_files WHERE user_id = ?1 AND status = 'done'",
            params![user_id],
            |r| r.get(0),
        )?;
        Ok(c.max(1) as usize)
    })
}

pub fn upsert_node(db: &Database, node: &GraphNode) -> AppResult<GraphNode> {
    let now = now_iso();
    db.with_conn(|conn| {
        let existing: Option<(String, f64, String, i64, String, String)> = conn
            .query_row(
                "SELECT user_id, confidence, source_ids, fact_count, description, born_at FROM graph_nodes WHERE id = ?1",
                params![node.id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
            )
            .optional()?;

        let merged = if let Some((owner, old_conf, old_sources_json, old_count, old_desc, born_at)) = existing {
            if owner != node.user_id {
                return Ok(node.clone());
            }
            let mut sources: HashSet<String> = serde_json::from_str::<Vec<String>>(&old_sources_json)
                .unwrap_or_default()
                .into_iter()
                .collect();
            for s in &node.source_ids {
                sources.insert(s.clone());
            }
            let mut sources_vec: Vec<String> = sources.into_iter().collect();
            sources_vec.sort();
            let conf = old_conf.max(node.confidence);
            let desc = if !node.description.is_empty() {
                node.description.clone()
            } else {
                old_desc
            };
            let fact_count = old_count + node.fact_count;

            conn.execute(
                "UPDATE graph_nodes SET description = ?2, confidence = ?3, source_ids = ?4, fact_count = ?5, updated_at = ?6 WHERE id = ?1",
                params![
                    node.id,
                    desc,
                    conf,
                    serde_json::to_string(&sources_vec).unwrap_or_else(|_| "[]".into()),
                    fact_count,
                    now
                ],
            )?;
            GraphNode {
                id: node.id.clone(),
                user_id: node.user_id.clone(),
                label: node.label.clone(),
                node_type: node.node_type.clone(),
                domain: node.domain.clone(),
                description: desc,
                confidence: conf,
                source_ids: sources_vec,
                fact_count,
                born_at,
                updated_at: now.clone(),
            }
        } else {
            let born = if node.born_at.is_empty() { now.clone() } else { node.born_at.clone() };
            conn.execute(
                "INSERT INTO graph_nodes (id, user_id, label, node_type, domain, description, confidence, source_ids, fact_count, born_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    node.id,
                    node.user_id,
                    node.label,
                    node.node_type,
                    node.domain,
                    node.description,
                    node.confidence,
                    serde_json::to_string(&node.source_ids).unwrap_or_else(|_| "[]".into()),
                    node.fact_count,
                    born,
                    now
                ],
            )?;
            let mut created = node.clone();
            created.born_at = born;
            created.updated_at = now.clone();
            created
        };

        // Keep FTS5 in sync
        conn.execute("DELETE FROM nodes_fts WHERE node_id = ?1", params![merged.id])?;
        conn.execute(
            "INSERT INTO nodes_fts (node_id, user_id, label, domain, description) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![merged.id, merged.user_id, merged.label, merged.domain, merged.description],
        )?;
        Ok(merged)
    })
}

pub fn upsert_edge(db: &Database, user_id: &str, edge: &GraphEdge) -> AppResult<()> {
    let now = now_iso();
    db.with_conn(|conn| {
        let valid_from = if edge.valid_from.is_empty() { &now } else { &edge.valid_from };
        conn.execute(
            "INSERT INTO graph_edges (user_id, source_id, target_id, relation, weight, edge_type, co_occur, valid_from, valid_until, ingested_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(user_id, source_id, target_id, relation) DO UPDATE SET
                weight = (weight + excluded.weight) / 2.0,
                co_occur = co_occur + 1,
                valid_until = NULL,
                ingested_at = excluded.ingested_at",
            params![
                user_id,
                edge.source,
                edge.target,
                edge.relation,
                edge.weight,
                edge.edge_type,
                edge.co_occur.max(1),
                valid_from,
                edge.valid_until,
                now
            ],
        )?;
        Ok(())
    })
}

pub fn load_all_nodes(db: &Database, user_id: Option<&str>) -> AppResult<Vec<GraphNode>> {
    db.with_conn(|conn| {
        let sql = if user_id.is_some() {
            "SELECT id, user_id, label, node_type, domain, description, confidence, source_ids, fact_count, born_at, updated_at
             FROM graph_nodes WHERE user_id = ?1 ORDER BY confidence DESC"
        } else {
            "SELECT id, user_id, label, node_type, domain, description, confidence, source_ids, fact_count, born_at, updated_at
             FROM graph_nodes ORDER BY confidence DESC"
        };
        let mut stmt = conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| {
            let src_json: String = r.get(7)?;
            Ok(GraphNode {
                id: r.get(0)?,
                user_id: r.get(1)?,
                label: r.get(2)?,
                node_type: r.get(3)?,
                domain: r.get(4)?,
                description: r.get(5)?,
                confidence: r.get(6)?,
                source_ids: serde_json::from_str(&src_json).unwrap_or_default(),
                fact_count: r.get(8)?,
                born_at: r.get(9)?,
                updated_at: r.get(10)?,
            })
        };
        let rows = if let Some(uid) = user_id {
            stmt.query_map(params![uid], mapper)?.collect::<rusqlite::Result<Vec<_>>>()?
        } else {
            stmt.query_map([], mapper)?.collect::<rusqlite::Result<Vec<_>>>()?
        };
        Ok(rows)
    })
}

pub fn load_all_edges(db: &Database, user_id: Option<&str>) -> AppResult<Vec<(String, GraphEdge)>> {
    db.with_conn(|conn| {
        let sql = if user_id.is_some() {
            "SELECT user_id, source_id, target_id, relation, weight, edge_type, co_occur, valid_from, valid_until, ingested_at
             FROM graph_edges WHERE user_id = ?1"
        } else {
            "SELECT user_id, source_id, target_id, relation, weight, edge_type, co_occur, valid_from, valid_until, ingested_at
             FROM graph_edges"
        };
        let mut stmt = conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, String>(0)?,
                GraphEdge {
                    source: r.get(1)?,
                    target: r.get(2)?,
                    relation: r.get(3)?,
                    weight: r.get(4)?,
                    edge_type: r.get(5)?,
                    co_occur: r.get(6)?,
                    valid_from: r.get(7)?,
                    valid_until: r.get(8)?,
                    ingested_at: r.get(9)?,
                },
            ))
        };
        let rows = if let Some(uid) = user_id {
            stmt.query_map(params![uid], mapper)?.collect::<rusqlite::Result<Vec<_>>>()?
        } else {
            stmt.query_map([], mapper)?.collect::<rusqlite::Result<Vec<_>>>()?
        };
        Ok(rows)
    })
}

pub fn insert_fact(db: &Database, fact: &ExtractedFact) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO extracted_facts (
                id, user_id, source_file_id, head_entity, head_node_id, relation, tail_entity, tail_node_id,
                domain, confidence, valid_from, valid_until, is_atemporal, last_verified, decay_rate,
                is_stale, source_text, extraction_method, created_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19)",
            params![
                fact.id,
                fact.user_id,
                fact.source_file_id,
                fact.head_entity,
                fact.head_node_id,
                fact.relation,
                fact.tail_entity,
                fact.tail_node_id,
                fact.domain,
                fact.confidence,
                fact.valid_from,
                fact.valid_until,
                fact.is_atemporal as i64,
                fact.last_verified,
                fact.decay_rate,
                fact.is_stale as i64,
                fact.source_text,
                fact.extraction_method,
                fact.created_at,
            ],
        )?;
        Ok(())
    })
}

pub fn list_active_facts(db: &Database, user_id: &str) -> AppResult<Vec<ExtractedFact>> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, user_id, source_file_id, head_entity, head_node_id, relation, tail_entity, tail_node_id,
                    domain, confidence, valid_from, valid_until, is_atemporal, last_verified, decay_rate,
                    is_stale, source_text, extraction_method, created_at
             FROM extracted_facts WHERE user_id = ?1 AND is_stale = 0",
        )?;
        let rows = stmt.query_map(params![user_id], |r| {
            Ok(ExtractedFact {
                id: r.get(0)?,
                user_id: r.get(1)?,
                source_file_id: r.get(2)?,
                head_entity: r.get(3)?,
                head_node_id: r.get(4)?,
                relation: r.get(5)?,
                tail_entity: r.get(6)?,
                tail_node_id: r.get(7)?,
                domain: r.get(8)?,
                confidence: r.get(9)?,
                valid_from: r.get(10)?,
                valid_until: r.get(11)?,
                is_atemporal: r.get::<_, i64>(12)? != 0,
                last_verified: r.get(13)?,
                decay_rate: r.get(14)?,
                is_stale: r.get::<_, i64>(15)? != 0,
                source_text: r.get(16)?,
                extraction_method: r.get(17)?,
                created_at: r.get(18)?,
            })
        })?;
        rows.collect()
    })
}

pub fn update_fact_confidence(
    db: &Database,
    fact_id: &str,
    new_confidence: f64,
    is_stale: bool,
    valid_until: Option<&str>,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE extracted_facts SET confidence = ?2, is_stale = ?3, valid_until = COALESCE(?4, valid_until) WHERE id = ?1",
            params![fact_id, new_confidence, is_stale as i64, valid_until],
        )?;
        Ok(())
    })
}

/// Reinforce an exact existing active fact (NOOP path): refresh last_verified & boost confidence.
pub fn reinforce_fact(db: &Database, fact_id: &str, new_confidence: f64, now: &str) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE extracted_facts SET confidence = MAX(confidence, ?2), last_verified = ?3, is_stale = 0, valid_until = NULL WHERE id = ?1",
            params![fact_id, new_confidence, now],
        )?;
        Ok(())
    })
}

/// Close a superseded fact's validity window without deleting history (bi-temporal invalidation).
pub fn invalidate_fact(db: &Database, fact_id: &str, valid_until: &str) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE extracted_facts SET valid_until = ?2, is_stale = 1 WHERE id = ?1",
            params![fact_id, valid_until],
        )?;
        Ok(())
    })
}

/// Close a superseded edge's validity window in SQLite while preserving full history.
pub fn invalidate_edge(
    db: &Database,
    user_id: &str,
    source_id: &str,
    target_id: &str,
    relation: &str,
    valid_until: &str,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE graph_edges SET valid_until = ?5 WHERE user_id = ?1 AND source_id = ?2 AND target_id = ?3 AND relation = ?4 AND valid_until IS NULL",
            params![user_id, source_id, target_id, relation, valid_until],
        )?;
        Ok(())
    })
}

pub fn update_node_confidence(db: &Database, node_id: &str, new_confidence: f64) -> AppResult<()> {
    let now = now_iso();
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE graph_nodes SET confidence = ?2, updated_at = ?3 WHERE id = ?1",
            params![node_id, new_confidence, now],
        )?;
        Ok(())
    })
}

pub fn insert_insight(
    db: &Database,
    user_id: &str,
    insight_type: &str,
    title: &str,
    body: &str,
    primary_domain: Option<&str>,
    secondary_domain: Option<&str>,
    node_ids: &[String],
    source_file_ids: &[String],
    confidence: f64,
) -> AppResult<String> {
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    db.with_conn(|conn| {
        // Avoid spamming exact duplicate titles within the same user
        let exists: Option<String> = conn
            .query_row(
                "SELECT id FROM insights WHERE user_id = ?1 AND title = ?2 AND is_dismissed = 0 LIMIT 1",
                params![user_id, title],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(existing_id) = exists {
            conn.execute(
                "UPDATE insights SET body = ?2, confidence = ?3, is_new = 1 WHERE id = ?1",
                params![existing_id, body, confidence],
            )?;
            return Ok(existing_id);
        }

        conn.execute(
            "INSERT INTO insights (id, user_id, insight_type, title, body, primary_domain, secondary_domain, node_ids, source_file_ids, confidence, is_pinned, is_dismissed, is_new, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,0,0,1,?11)",
            params![
                id,
                user_id,
                insight_type,
                title,
                body,
                primary_domain,
                secondary_domain,
                serde_json::to_string(node_ids).unwrap_or_else(|_| "[]".into()),
                serde_json::to_string(source_file_ids).unwrap_or_else(|_| "[]".into()),
                confidence,
                now
            ],
        )?;
        Ok(id)
    })
}

pub fn list_insights(
    db: &Database,
    user_id: &str,
    domain: Option<&str>,
    insight_type: Option<&str>,
    limit: usize,
    offset: usize,
) -> AppResult<Vec<InsightRecord>> {
    db.with_conn(|conn| {
        let mut sql = String::from(
            "SELECT id, insight_type, title, body, primary_domain, secondary_domain, node_ids, source_file_ids, confidence, is_pinned, is_new, created_at
             FROM insights WHERE user_id = ?1 AND is_dismissed = 0",
        );
        let mut bind_vals: Vec<rusqlite::types::Value> = vec![user_id.to_string().into()];
        if let Some(d) = domain {
            sql.push_str(" AND (primary_domain = ?2 OR secondary_domain = ?2)");
            bind_vals.push(d.to_string().into());
        }
        if let Some(t) = insight_type {
            let idx = bind_vals.len() + 1;
            sql.push_str(&format!(" AND insight_type = ?{idx}"));
            bind_vals.push(t.to_string().into());
        }
        let lim_idx = bind_vals.len() + 1;
        let off_idx = bind_vals.len() + 2;
        sql.push_str(&format!(" ORDER BY is_pinned DESC, created_at DESC LIMIT ?{lim_idx} OFFSET ?{off_idx}"));
        bind_vals.push((limit as i64).into());
        bind_vals.push((offset as i64).into());

        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(bind_vals), |r| {
            let body: String = r.get(3)?;
            let p_dom: Option<String> = r.get(4)?;
            let s_dom: Option<String> = r.get(5)?;
            let mut domains = Vec::new();
            if let Some(ref d) = p_dom {
                if d != "tunnel" && !domains.contains(d) {
                    domains.push(d.clone());
                }
            }
            if let Some(ref d) = s_dom {
                if d != "tunnel" && !domains.contains(d) {
                    domains.push(d.clone());
                }
            }
            let node_ids_json: String = r.get(6)?;
            let src_ids_json: String = r.get(7)?;
            let created_at: String = r.get(11)?;
            Ok(InsightRecord {
                id: r.get(0)?,
                insight_type: r.get(1)?,
                title: r.get(2)?,
                description: body.clone(),
                body,
                primary_domain: p_dom,
                secondary_domain: s_dom,
                domains,
                node_ids: serde_json::from_str(&node_ids_json).unwrap_or_default(),
                source_file_ids: serde_json::from_str(&src_ids_json).unwrap_or_default(),
                confidence: r.get(8)?,
                is_pinned: r.get::<_, i64>(9)? != 0,
                is_new: r.get::<_, i64>(10)? != 0,
                timestamp: created_at.clone(),
                created_at,
            })
        })?;
        rows.collect()
    })
}

pub fn toggle_pin_insight(db: &Database, user_id: &str, insight_id: &str) -> AppResult<Option<bool>> {
    db.with_conn(|conn| {
        let current: Option<i64> = conn
            .query_row(
                "SELECT is_pinned FROM insights WHERE id = ?1 AND user_id = ?2",
                params![insight_id, user_id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(cur) = current {
            let next = if cur == 0 { 1 } else { 0 };
            conn.execute(
                "UPDATE insights SET is_pinned = ?2 WHERE id = ?1",
                params![insight_id, next],
            )?;
            Ok(Some(next == 1))
        } else {
            Ok(None)
        }
    })
}

pub fn dismiss_insight(db: &Database, user_id: &str, insight_id: &str) -> AppResult<bool> {
    db.with_conn(|conn| {
        let changed = conn.execute(
            "UPDATE insights SET is_dismissed = 1 WHERE id = ?1 AND user_id = ?2",
            params![insight_id, user_id],
        )?;
        Ok(changed > 0)
    })
}

pub fn search_drawers_fts(db: &Database, user_id: &str, query: &str, limit: usize) -> AppResult<Vec<DrawerHit>> {
    let fts_query = sanitize_fts_query(query);
    if fts_query.is_empty() {
        return Ok(vec![]);
    }
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT file_id, filename, domain, snippet(drawers_fts, 4, '', '', ' ... ', 24), bm25(drawers_fts)
             FROM drawers_fts
             WHERE drawers_fts MATCH ?1 AND user_id = ?2
             ORDER BY bm25(drawers_fts)
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![fts_query, user_id, limit as i64], |r| {
            Ok(DrawerHit {
                file_id: r.get(0)?,
                filename: r.get(1)?,
                domain: r.get(2)?,
                snippet: r.get(3)?,
                rank: r.get(4)?,
            })
        })?;
        rows.collect()
    })
}

pub fn search_nodes_fts(db: &Database, user_id: &str, query: &str, limit: usize) -> AppResult<Vec<(String, f64)>> {
    let fts_query = sanitize_fts_query(query);
    if fts_query.is_empty() {
        return Ok(vec![]);
    }
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT node_id, bm25(nodes_fts) FROM nodes_fts
             WHERE nodes_fts MATCH ?1 AND user_id = ?2
             ORDER BY bm25(nodes_fts)
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![fts_query, user_id, limit as i64], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
        rows.collect()
    })
}

fn sanitize_fts_query(raw: &str) -> String {
    raw.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| w.len() >= 2)
        .map(|w| format!("\"{w}\"*"))
        .collect::<Vec<_>>()
        .join(" OR ")
}

pub fn save_conversation_message(
    db: &Database,
    user_id: &str,
    session_id: &str,
    role: &str,
    content: &str,
    node_refs: &[String],
) -> AppResult<()> {
    let now = now_iso();
    let msg_id = Uuid::new_v4().to_string();
    let title: String = content.chars().take(60).collect();
    db.with_conn(|conn| {
        conn.execute(
            "INSERT OR IGNORE INTO conversation_sessions (id, user_id, title, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![session_id, user_id, title, now],
        )?;
        conn.execute(
            "UPDATE conversation_sessions SET updated_at = ?2 WHERE id = ?1",
            params![session_id, now],
        )?;
        conn.execute(
            "INSERT INTO conversation_messages (id, session_id, user_id, role, content, node_refs, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                msg_id,
                session_id,
                user_id,
                role,
                content,
                serde_json::to_string(node_refs).unwrap_or_else(|_| "[]".into()),
                now
            ],
        )?;
        Ok(())
    })
}

pub fn list_session_messages(
    db: &Database,
    user_id: &str,
    session_id: &str,
    limit: usize,
) -> AppResult<Vec<ChatMessageRecord>> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, session_id, role, content, node_refs, created_at
             FROM conversation_messages
             WHERE session_id = ?1 AND user_id = ?2
             ORDER BY created_at ASC LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![session_id, user_id, limit as i64], |r| {
            let refs_json: String = r.get(4)?;
            Ok(ChatMessageRecord {
                id: r.get(0)?,
                session_id: r.get(1)?,
                role: r.get(2)?,
                content: r.get(3)?,
                node_refs: serde_json::from_str(&refs_json).unwrap_or_default(),
                created_at: r.get(5)?,
            })
        })?;
        rows.collect()
    })
}

pub fn list_sessions(db: &Database, user_id: &str, limit: usize) -> AppResult<Vec<ConversationSessionRecord>> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, title, created_at, updated_at FROM conversation_sessions
             WHERE user_id = ?1 ORDER BY updated_at DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![user_id, limit as i64], |r| {
            Ok(ConversationSessionRecord {
                id: r.get(0)?,
                title: r.get::<_, Option<String>>(1)?.unwrap_or_else(|| "Conversation".into()),
                created_at: r.get(2)?,
                updated_at: r.get(3)?,
            })
        })?;
        rows.collect()
    })
}

pub fn log_metabolism_pass(db: &Database, user_id: &str, result: &MetabolismResult) -> AppResult<()> {
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO metabolism_logs (id, user_id, pass_type, nodes_checked, facts_updated, issues_found, tunnels_found, kappa_before, kappa_after, duration_ms, summary, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                id,
                user_id,
                result.pass_type,
                result.nodes_checked as i64,
                result.facts_updated as i64,
                result.issues_found as i64,
                result.tunnels_found as i64,
                result.kappa_before,
                result.kappa_after,
                result.duration_ms as i64,
                serde_json::to_string(&result.details).unwrap_or_else(|_| "{}".into()),
                now
            ],
        )?;
        Ok(())
    })
}

pub fn list_all_user_ids(db: &Database) -> AppResult<Vec<String>> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare("SELECT id FROM users")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect()
    })
}
