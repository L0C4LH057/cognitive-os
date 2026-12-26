use axum::{
    extract::{Path, Query, State},
    response::sse::{Event, KeepAlive, Sse},
    Json,
};
use futures::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use std::convert::Infallible;
use std::sync::Arc;
use tokio_stream::Stream;

use crate::auth::{verify_jwt, AuthUser};
use crate::db::repo;
use crate::error::{AppError, AppResult};
use crate::intelligence::{conversation, insights, llm::ChatMessage};
use crate::metabolism;
use crate::state::AppState;

// ── Auth ───────────────────────────────────────

#[derive(Deserialize)]
pub struct AuthVerifyRequest {
    pub token: String,
}

pub async fn verify_auth(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AuthVerifyRequest>,
) -> AppResult<Json<Value>> {
    let claims = verify_jwt(&req.token, &state.config.jwt_secret)?;
    let email = claims.email.unwrap_or_default();
    let user = repo::ensure_user(&state.db, &claims.sub, &email)?;
    Ok(Json(json!({
        "user_id": user.id,
        "email": user.email,
        "display_name": user.display_name,
        "onboarding_done": user.onboarding_done,
        "brain_age_days": user.brain_age_days,
    })))
}

// ── Graph ──────────────────────────────────────

#[derive(Deserialize)]
pub struct GraphQuery {
    pub domain: Option<String>,
    pub born_before: Option<String>,
}

pub async fn get_full_graph(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Query(q): Query<GraphQuery>,
) -> AppResult<Json<Value>> {
    let nodes = state
        .graph
        .get_nodes(&user.id, q.domain.as_deref(), None, q.born_before.as_deref());
    let edges = state
        .graph
        .get_edges(&user.id, None, None, q.born_before.as_deref());
    let stats = state.graph.stats(&user.id);
    Ok(Json(json!({
        "nodes": nodes,
        "edges": edges,
        "stats": stats,
    })))
}

pub async fn get_graph_stats(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<Json<Value>> {
    let stats = state.graph.stats(&user.id);
    let coherence = state.graph.coherence(&user.id);
    Ok(Json(json!({
        "nodes": stats.nodes,
        "edges": stats.edges,
        "tunnels": stats.tunnels,
        "kappa": coherence.kappa,
        "dissipation": coherence.dissipation,
        "cross_domain_ratio": coherence.cross_domain_ratio,
        "avg_confidence": coherence.avg_confidence,
        "semantic_entropy": coherence.semantic_entropy,
        "domain_distribution": coherence.domain_distribution,
    })))
}

pub async fn get_neighborhood(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(node_id): Path<String>,
) -> AppResult<Json<Value>> {
    let activation = state.graph.spreading_activation(
        &user.id,
        &[node_id.clone()],
        state.config.spreading_activation_max_depth.min(2),
        state.config.spreading_activation_decay,
    );
    let node_map = state.graph.get_node_map(&user.id);
    let center = node_map.get(&node_id).cloned();
    let neighbors: Vec<_> = activation
        .into_iter()
        .filter_map(|(id, _)| node_map.get(&id).cloned())
        .collect();
    let edges = state.graph.get_edges(&user.id, Some(&node_id), None, None);
    Ok(Json(json!({
        "center_node": center,
        "neighbors": neighbors,
        "edges": edges,
    })))
}

pub async fn get_tunnels(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<Json<Value>> {
    let tunnels = state
        .graph
        .discover_tunnels(&user.id, None, state.config.tunnel_discovery_threshold)?;
    Ok(Json(serde_json::to_value(tunnels).unwrap_or(json!([]))))
}

pub async fn get_timeline(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<Json<Value>> {
    let frames = state.graph.timeline_frames(&user.id);
    Ok(Json(json!({ "frames": frames })))
}

// ── Insights ───────────────────────────────────

#[derive(Deserialize)]
pub struct InsightsQuery {
    pub domain: Option<String>,
    pub insight_type: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

pub async fn get_insights_feed(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Query(q): Query<InsightsQuery>,
) -> AppResult<Json<Value>> {
    let limit = q.limit.unwrap_or(20).min(100);
    let offset = q.offset.unwrap_or(0);
    let rows = repo::list_insights(
        &state.db,
        &user.id,
        q.domain.as_deref(),
        q.insight_type.as_deref(),
        limit,
        offset,
    )?;
    Ok(Json(serde_json::to_value(rows).unwrap_or(json!([]))))
}

pub async fn get_weekly_digest(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<Json<Value>> {
    Ok(Json(insights::build_weekly_digest(&state, &user.id).await))
}

pub async fn pin_insight(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(insight_id): Path<String>,
) -> AppResult<Json<Value>> {
    let pinned = repo::toggle_pin_insight(&state.db, &user.id, &insight_id)?
        .ok_or_else(|| AppError::NotFound("Insight not found".into()))?;
    Ok(Json(json!({ "pinned": pinned })))
}

pub async fn dismiss_insight(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(insight_id): Path<String>,
) -> AppResult<Json<Value>> {
    let ok = repo::dismiss_insight(&state.db, &user.id, &insight_id)?;
    if !ok {
        return Err(AppError::NotFound("Insight not found".into()));
    }
    Ok(Json(json!({ "dismissed": true })))
}

// ── Conversation (Proper SSE `data:` streaming!) ──

#[derive(Deserialize)]
pub struct MessageRequest {
    pub message: String,
    pub session_id: Option<String>,
    #[serde(default)]
    pub history: Vec<ChatMessage>,
}

pub async fn send_message(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(req): Json<MessageRequest>,
) -> AppResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    if req.message.trim().is_empty() {
        return Err(AppError::BadRequest("Message cannot be empty".into()));
    }
    let _ = repo::ensure_user(&state.db, &user.id, &user.email);

    let prepared = conversation::prepare_conversation(
        state,
        user.id,
        req.message,
        req.session_id,
        req.history,
    )
    .await;

    let session_id = prepared.session_id;
    let citations = prepared.citations;
    let mut text_stream = prepared.stream;

    let sse_stream = async_stream::stream! {
        // Send metadata event first (session_id + real citations)
        let meta = json!({ "session_id": session_id, "citations": citations });
        yield Ok(Event::default().event("meta").data(meta.to_string()));

        // Stream tokens with standard SSE `data: ` framing (fixes Python/frontend mismatch!)
        while let Some(chunk) = text_stream.next().await {
            yield Ok(Event::default().data(chunk));
        }

        yield Ok(Event::default().event("done").data("[DONE]"));
    };

    Ok(Sse::new(sse_stream).keep_alive(KeepAlive::default()))
}

pub async fn get_suggestions(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<Json<Value>> {
    let qs = conversation::suggested_questions(&state, &user.id).await;
    Ok(Json(serde_json::to_value(qs).unwrap_or(json!([]))))
}

pub async fn list_sessions(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<Json<Value>> {
    let sessions = repo::list_sessions(&state.db, &user.id, 30)?;
    Ok(Json(serde_json::to_value(sessions).unwrap_or(json!([]))))
}

pub async fn get_session_messages(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(session_id): Path<String>,
) -> AppResult<Json<Value>> {
    let msgs = repo::list_session_messages(&state.db, &user.id, &session_id, 100)?;
    Ok(Json(serde_json::to_value(msgs).unwrap_or(json!([]))))
}

// ── Domains ────────────────────────────────────

pub async fn get_domain_summary(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(domain_name): Path<String>,
) -> AppResult<Json<Value>> {
    let nodes = state.graph.get_nodes(&user.id, Some(&domain_name), None, None);
    let node_ids: std::collections::HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let all_edges = state.graph.get_edges(&user.id, None, None, None);
    let cross_edges: Vec<_> = all_edges
        .into_iter()
        .filter(|e| node_ids.contains(e.source.as_str()) != node_ids.contains(e.target.as_str()))
        .take(20)
        .collect();
    let domain_insights = repo::list_insights(&state.db, &user.id, Some(&domain_name), None, 20, 0)?;

    Ok(Json(json!({
        "domain": domain_name,
        "node_count": nodes.len(),
        "nodes": nodes,
        "cross_domain_connections": cross_edges,
        "insights_count": domain_insights.len(),
    })))
}

// ── Metabolism ─────────────────────────────────

pub async fn trigger_metabolism(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(pass_type): Path<String>,
) -> AppResult<Json<Value>> {
    let valid = ["lint", "resurface", "red_team", "horizon", "decay"];
    if !valid.contains(&pass_type.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid pass type. Choose from: {valid:?}"
        )));
    }
    let result = metabolism::run_pass(&state, &user.id, &pass_type)
        .await
        .map_err(AppError::BadRequest)?;
    Ok(Json(serde_json::to_value(result).unwrap_or(json!({}))))
}

pub async fn get_coherence(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<Json<Value>> {
    let c = state.graph.coherence(&user.id);
    Ok(Json(serde_json::to_value(c).unwrap_or(json!({}))))
}
