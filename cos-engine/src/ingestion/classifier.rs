use crate::db::models::ALL_DOMAINS;
use crate::intelligence::llm::LLMRouter;

const DOMAIN_SIGNATURES: &[(&str, &[&str])] = &[
    (
        "finance",
        &[
            "income", "salary", "revenue", "expense", "budget", "invoice", "payment",
            "bank", "account", "transfer", "balance", "naira", "ngn", "cost", "profit",
            "loss", "tax", "investment", "savings", "receipt", "transaction", "debit",
            "credit", "₦", "$", "price", "runway", "mrR", "billing",
        ],
    ),
    (
        "projects",
        &[
            "project", "task", "deliverable", "deadline", "milestone", "sprint",
            "feature", "build", "deploy", "client", "scope", "roadmap", "notion",
            "github", "jira", "launch", "release", "automation", "architecture", "v1",
        ],
    ),
    (
        "goals",
        &[
            "goal", "vision", "mission", "purpose", "intention", "want to", "plan to",
            "aspire", "dream", "target", "objective", "strategy", "growth", "achieve",
            "milestone", "life plan", "by 2025", "by 2026", "by 2027",
        ],
    ),
    (
        "people",
        &[
            "meeting with", "talked to", "introduction", "colleague", "client",
            "contact", "relationship", "follow up", "linkedin", "whatsapp", "phone call",
            "friend", "partner", "collaborator", "team", "mentor",
        ],
    ),
    (
        "personal",
        &[
            "prayer", "faith", "journal", "reflection", "gratitude", "feeling", "health",
            "exercise", "diet", "sleep", "mental", "therapy", "personal", "family",
            "values", "spiritual", "habit", "mood",
        ],
    ),
    (
        "knowledge",
        &[
            "research", "notes", "learning", "study", "article", "paper", "concept",
            "theory", "definition", "explanation", "summary", "course", "book",
            "tutorial", "documentation", "wiki", "rust", "algorithm",
        ],
    ),
];

/// Fast zero-LLM domain classification with optional LLM fallback for ambiguous docs.
pub async fn classify_domain(text: &str, filename: &str, llm: &LLMRouter) -> (String, f64) {
    let text_sample: String = text.chars().take(4000).collect();
    let text_lower = text_sample.to_lowercase();
    let fname_lower = filename.to_lowercase();

    let mut best_domain = "personal";
    let mut best_score = 0.0f64;

    for &(domain, keywords) in DOMAIN_SIGNATURES {
        let mut hits = 0.0f64;
        for kw in keywords {
            let kw_l = kw.to_lowercase();
            if text_lower.contains(&kw_l) {
                hits += 1.0;
            }
            if fname_lower.contains(&kw_l) {
                hits += 3.0;
            }
        }
        // Score by weighted hit count (avoids penalizing domains with larger keyword dictionaries)
        let score = hits;
        if score > best_score {
            best_score = score;
            best_domain = domain;
        }
    }

    if best_score >= 2.0 {
        let confidence = (0.50 + (best_score * 0.08)).min(0.95);
        return (best_domain.to_string(), (confidence * 100.0).round() / 100.0);
    }

    // Ambiguous — fall back to LLM router if available
    if llm.available() {
        let sys = "Classify personal documents into exactly one life domain. Respond ONLY with JSON: {\"domain\": \"<domain>\", \"confidence\": 0.0}";
        let preview: String = text.chars().take(1500).collect();
        let user = format!("Filename: {filename}\nDomains: {ALL_DOMAINS:?}\n\nContent:\n{preview}");
        if let Some(val) = llm.complete_json(sys, &user, Some(100)).await {
            if let (Some(dom), Some(conf)) = (val["domain"].as_str(), val["confidence"].as_f64()) {
                if ALL_DOMAINS.contains(&dom) {
                    return (dom.to_string(), conf.clamp(0.1, 0.99));
                }
            }
        }
    }

    (best_domain.to_string(), 0.45)
}
