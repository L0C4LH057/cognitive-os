use serde::{Deserialize, Serialize};

pub const ALL_DOMAINS: &[&str] = &[
    "goals",
    "finance",
    "projects",
    "people",
    "personal",
    "knowledge",
];

pub fn domain_description(domain: &str) -> &'static str {
    match domain {
        "goals" => "Your intentions, vision, and life purpose",
        "finance" => "Income, expenses, investments, and savings",
        "projects" => "Active work, deliverables, and timelines",
        "people" => "Relationships, collaborators, and network",
        "personal" => "Values, health, faith, and reflection",
        "knowledge" => "Learning, notes, research, and ideas",
        _ => "Cross-domain knowledge",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub user_id: String,
    pub label: String,
    #[serde(rename = "type")]
    pub node_type: String,
    pub domain: String,
    pub description: String,
    pub confidence: f64,
    pub source_ids: Vec<String>,
    pub fact_count: i64,
    pub born_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub relation: String,
    pub weight: f64,
    pub edge_type: String,
    pub co_occur: i64,
    pub valid_from: String,
    pub valid_until: Option<String>,
    pub ingested_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedFact {
    pub id: String,
    pub user_id: String,
    pub source_file_id: Option<String>,
    pub head_entity: String,
    pub head_node_id: Option<String>,
    pub relation: String,
    pub tail_entity: String,
    pub tail_node_id: Option<String>,
    pub domain: String,
    pub confidence: f64,
    pub valid_from: String,
    pub valid_until: Option<String>,
    pub is_atemporal: bool,
    pub last_verified: String,
    pub decay_rate: f64,
    pub is_stale: bool,
    pub source_text: String,
    pub extraction_method: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceFileRecord {
    pub id: String,
    pub user_id: String,
    pub filename: String,
    pub original_name: String,
    pub file_type: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub storage_key: Option<String>,
    pub domain: Option<String>,
    pub classification_confidence: f64,
    pub status: String,
    pub error_message: Option<String>,
    pub fact_count: i64,
    pub node_count: i64,
    pub edge_count: i64,
    pub tunnel_count: i64,
    pub extracted_text_preview: Option<String>,
    pub created_at: String,
    pub processed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightRecord {
    pub id: String,
    #[serde(rename = "type")]
    pub insight_type: String,
    pub title: String,
    pub body: String,
    /// Frontend-friendly alias matching src/lib/api.ts
    pub description: String,
    pub primary_domain: Option<String>,
    pub secondary_domain: Option<String>,
    /// Frontend-friendly alias matching src/lib/api.ts
    pub domains: Vec<String>,
    pub node_ids: Vec<String>,
    pub source_file_ids: Vec<String>,
    pub confidence: f64,
    pub is_pinned: bool,
    pub is_new: bool,
    pub created_at: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelInfo {
    pub source_id: String,
    pub source_domain: String,
    pub source_label: String,
    pub target_id: String,
    pub target_domain: String,
    pub target_label: String,
    pub mutual_information: f64,
    pub shared_sources: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoherenceMetrics {
    pub kappa: f64,
    pub dissipation: f64,
    pub total_nodes: usize,
    pub total_edges: usize,
    pub cross_domain_ratio: f64,
    pub avg_confidence: f64,
    pub semantic_entropy: f64,
    pub domain_distribution: std::collections::BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphStats {
    pub nodes: usize,
    pub edges: usize,
    pub tunnels: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawerHit {
    pub file_id: String,
    pub filename: String,
    pub domain: String,
    pub snippet: String,
    pub rank: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessageRecord {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub content: String,
    pub node_refs: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationSessionRecord {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetabolismResult {
    pub pass_type: String,
    pub kappa_before: f64,
    pub kappa_after: f64,
    pub delta_kappa: f64,
    pub nodes_checked: usize,
    pub facts_updated: usize,
    pub issues_found: usize,
    pub tunnels_found: usize,
    pub duration_ms: u64,
    pub details: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRecord {
    pub id: String,
    pub email: String,
    pub display_name: Option<String>,
    pub timezone: String,
    pub active_domains: Vec<String>,
    pub brain_age_days: i64,
    pub onboarding_done: bool,
}
