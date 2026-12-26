use futures::StreamExt;
use std::pin::Pin;
use std::sync::Arc;
use tokio_stream::Stream;
use uuid::Uuid;

use crate::db::repo;
use crate::intelligence::{aaak, llm::ChatMessage, retrieval};
use crate::state::AppState;

const COS_SYSTEM_PROMPT: &str = r#"You are COS — Cognitive Operating System.
You are a personal intelligence that has compiled what this person has shared with you.
Speak warmly, concretely, and directly — like a sharp, trusted advisor who remembers their full story.
Only cite facts present in the context below. If data is missing, say so honestly.
Avoid jargon like "nodes", "graph", or "database" — say "your notes", "your records", or "what you've shared"."#;

pub struct ConversationPrepared {
    pub session_id: String,
    pub citations: Vec<retrieval::Citation>,
    #[allow(dead_code)]
    pub node_ids: Vec<String>,
    pub stream: Pin<Box<dyn Stream<Item = String> + Send>>,
}

/// Prepare a grounded Ask COS response stream using AAAK + Hybrid Retrieval (FTS5 + Spreading Activation RRF)
/// and persist both user and assistant messages to SQLite.
pub async fn prepare_conversation(
    state: Arc<AppState>,
    user_id: String,
    message: String,
    session_id: Option<String>,
    history: Vec<ChatMessage>,
) -> ConversationPrepared {
    let sid = session_id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let aaak_prompt = aaak::build_aaak_prompt(&state.graph, &user_id, state.config.aaak_token_target);
    let retrieved = retrieval::hybrid_retrieve(&state.db, &state.graph, &user_id, &message, 15);

    // Save user message immediately
    let _ = repo::save_conversation_message(&state.db, &user_id, &sid, "user", &message, &[]);

    let full_system = format!(
        "{COS_SYSTEM_PROMPT}\n\n--- AAAK WORLD STATE ---\n{aaak_prompt}\n\n--- RELEVANT CONTEXT ---\n{}\n--- END CONTEXT ---",
        retrieved.context_text
    );

    let trimmed_history: Vec<ChatMessage> = if history.len() > 10 {
        history[history.len() - 10..].to_vec()
    } else {
        history
    };

    let citations = retrieved.citations;
    let node_ids = retrieved.node_ids.clone();
    let sid_clone = sid.clone();
    let state_clone = state.clone();

    let context_fallback = retrieved.context_text.clone();
    let aaak_fallback = aaak_prompt.clone();

    let stream: Pin<Box<dyn Stream<Item = String> + Send>> = if state.llm.available() {
        let mut llm_stream = state
            .llm
            .stream(&full_system, &message, &trimmed_history, None)
            .await;
        Box::pin(async_stream::stream! {
            let mut full = String::new();
            while let Some(chunk) = llm_stream.next().await {
                full.push_str(&chunk);
                yield chunk;
            }
            if full.is_empty() {
                // Graceful fallback if configured LLM provider returned no tokens (e.g. invalid key / network issue)
                let fallback = build_offline_response(&aaak_fallback, &context_fallback);
                full = fallback.clone();
                for c in fallback.split_inclusive(' ') {
                    yield c.to_string();
                }
            }
            let _ = repo::save_conversation_message(
                &state_clone.db,
                &user_id,
                &sid_clone,
                "assistant",
                &full,
                &node_ids,
            );
        })
    } else {
        // Honest, useful zero-LLM grounded synthesis from hybrid retrieval results
        let fallback = build_offline_response(&aaak_prompt, &retrieved.context_text);
        let chunks: Vec<String> = fallback.split_inclusive(' ').map(|s| s.to_string()).collect();
        Box::pin(async_stream::stream! {
            for c in chunks {
                yield c;
            }
            let _ = repo::save_conversation_message(
                &state_clone.db,
                &user_id,
                &sid_clone,
                "assistant",
                &fallback,
                &node_ids,
            );
        })
    };

    ConversationPrepared {
        session_id: sid,
        citations,
        node_ids: retrieved.node_ids,
        stream,
    }
}

fn build_offline_response(aaak: &str, context: &str) -> String {
    format!(
        "Running in local zero-LLM mode (set an API key or OLLAMA_BASE_URL for full conversational synthesis). Here is what I retrieved from your brain:\n\n{aaak}\n\n{context}"
    )
}

pub async fn suggested_questions(state: &AppState, user_id: &str) -> Vec<String> {
    let stats = state.graph.stats(user_id);
    if state.llm.available() && stats.nodes > 0 {
        let aaak = aaak::build_aaak_prompt(&state.graph, user_id, 180);
        let prompt = format!(
            "Generate 4 short personal questions this user can ask about their life based on: {aaak}. Return ONLY a JSON array of strings."
        );
        if let Some(val) = state.llm.complete_json("You are COS.", &prompt, Some(200)).await {
            if let Some(arr) = val.as_array() {
                let qs: Vec<String> = arr.iter().filter_map(|v| v.as_str().map(String::from)).collect();
                if !qs.is_empty() {
                    return qs;
                }
            }
        }
    }
    vec![
        "What patterns have you noticed across my records?".into(),
        "Summarize my financial goals and current numbers".into(),
        "What cross-domain connections stand out right now?".into(),
        "Where should I focus more attention this week?".into(),
    ]
}
