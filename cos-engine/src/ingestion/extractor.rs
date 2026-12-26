use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::LazyLock;

use crate::intelligence::llm::LLMRouter;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawFact {
    pub head: String,
    pub relation: String,
    pub tail: String,
    pub confidence: f64,
    pub source_text: String,
    pub method: String,
    #[serde(default)]
    pub is_temporal: bool,
}

static RE_FINANCE_KV: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(total revenue|net profit|monthly income|income|revenue|salary|profit|savings goal|current savings|expenses?)\s*[:\-–=]\s*([₦$€£]?[\d,]+(?:\.\d+)?(?:\s*(?:by|per|/|in)\s*[\w\s]+)?)").unwrap()
});
static RE_FINANCE_TX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)([A-Z][\w\s]{2,40}?)\s+(?:earned|received|paid|spent|charges?|costs?)\s+([₦$€£][\d,]+(?:\.\d+)?)").unwrap()
});
static RE_PROJECT_KV: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(project|client|deadline|status|depends on|revenue target|milestone)\s*[:\-]\s*([^\n]{3,100})").unwrap()
});
static RE_GOAL_WANT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:want to|plan to|goal is to|intend to|aim to)\s+([^\.\n,]{4,80})(?:\s+by\s+([^\.\n,]{3,40}))?").unwrap()
});
static RE_PEOPLE_REL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"([A-Z][a-z]+(?:\s+[A-Z][a-z]+)?)\s+(?:works? at|is at|joined|founded|leads?)\s+([A-Z][\w\s]{2,40})").unwrap()
});
static RE_MONEY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[₦$€£]\s?[\d,]+(?:\.\d+)?").unwrap()
});
static RE_CAP_ENTITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b([A-Z][a-zA-Z0-9]+(?:\s+[A-Z][a-zA-Z0-9]+){0,2})\b").unwrap()
});

const STOP_ENTITIES: &[&str] = &[
    "The", "This", "That", "These", "Those", "With", "From", "When", "Where",
    "What", "Which", "Total", "Current", "Monthly", "Annual", "Features",
    "Summary", "Status", "Client", "Project", "Deadline", "Expenses", "Report",
    "Notes", "Yes", "No", "Let", "Can", "Will", "Sheet", "January", "February",
    "March", "April", "May", "June", "July", "August", "September", "October",
    "November", "December",
];

/// Fast zero-LLM extraction using compiled regex patterns + sentence-level entity co-occurrence.
pub fn extract_facts_fast(text: &str, domain: &str) -> Vec<RawFact> {
    let mut facts = Vec::new();
    let sample: String = text.chars().take(60_000).collect();

    // 1. Domain-specific structured key-value & action patterns
    if domain == "finance" || domain == "projects" || domain == "goals" {
        for cap in RE_FINANCE_KV.captures_iter(&sample) {
            let head = clean_entity(&cap[1]);
            let tail = clean_entity(&cap[2]);
            if head.len() >= 2 && tail.len() >= 2 {
                facts.push(RawFact {
                    head,
                    relation: "HAS_VALUE".into(),
                    tail,
                    confidence: 0.85,
                    source_text: cap[0].trim().chars().take(240).collect(),
                    method: "regex".into(),
                    is_temporal: true,
                });
            }
        }
        for cap in RE_FINANCE_TX.captures_iter(&sample) {
            let head = clean_entity(&cap[1]);
            let tail = clean_entity(&cap[2]);
            if head.len() >= 2 && tail.len() >= 2 {
                facts.push(RawFact {
                    head,
                    relation: "FINANCIAL_AMOUNT".into(),
                    tail,
                    confidence: 0.82,
                    source_text: cap[0].trim().chars().take(240).collect(),
                    method: "regex".into(),
                    is_temporal: true,
                });
            }
        }
    }

    for cap in RE_PROJECT_KV.captures_iter(&sample) {
        let key = cap[1].trim().to_lowercase();
        let val = clean_entity(&cap[2]);
        if val.len() >= 2 {
            let relation = match key.as_str() {
                "deadline" => "HAS_DEADLINE",
                "depends on" => "DEPENDS_ON",
                "status" => "HAS_STATUS",
                "client" => "HAS_CLIENT",
                "revenue target" => "TARGETS_REVENUE",
                _ => "DEFINES",
            };
            facts.push(RawFact {
                head: cap[1].trim().to_string(),
                relation: relation.into(),
                tail: val,
                confidence: 0.82,
                source_text: cap[0].trim().chars().take(240).collect(),
                method: "regex".into(),
                is_temporal: key == "deadline" || key == "status",
            });
        }
    }

    for cap in RE_GOAL_WANT.captures_iter(&sample) {
        let goal = clean_entity(&cap[1]);
        let when = cap.get(2).map(|m| clean_entity(m.as_str())).unwrap_or_else(|| "Future".into());
        if goal.len() >= 4 {
            facts.push(RawFact {
                head: "User Goal".into(),
                relation: "WANTS_TO_ACHIEVE".into(),
                tail: if when != "Future" { format!("{goal} (by {when})") } else { goal },
                confidence: 0.80,
                source_text: cap[0].trim().chars().take(240).collect(),
                method: "regex".into(),
                is_temporal: when != "Future",
            });
        }
    }

    for cap in RE_PEOPLE_REL.captures_iter(&sample) {
        let person = clean_entity(&cap[1]);
        let org = clean_entity(&cap[2]);
        if person.len() >= 2 && org.len() >= 2 {
            facts.push(RawFact {
                head: person,
                relation: "WORKS_WITH".into(),
                tail: org,
                confidence: 0.80,
                source_text: cap[0].trim().chars().take(240).collect(),
                method: "regex".into(),
                is_temporal: false,
            });
        }
    }

    // 2. Line/sentence entity co-occurrence (fast local NER equivalent)
    for line in sample.lines() {
        let trimmed = line.trim();
        if trimmed.len() < 8 {
            continue;
        }
        let mut ents: Vec<String> = Vec::new();
        for cap in RE_CAP_ENTITY.captures_iter(trimmed) {
            let e = cap[1].trim();
            if e.len() >= 3 && !STOP_ENTITIES.contains(&e) && !ents.iter().any(|x| x == e) {
                ents.push(e.to_string());
            }
        }
        for m in RE_MONEY.find_iter(trimmed) {
            let e = m.as_str().trim().to_string();
            if !ents.contains(&e) {
                ents.push(e);
            }
        }
        if ents.len() >= 2 {
            for i in 0..ents.len().min(4) {
                for j in (i + 1)..ents.len().min(4) {
                    let rel = if ents[j].starts_with(['₦', '$', '€', '£']) {
                        "HAS_AMOUNT"
                    } else {
                        "RELATED_TO"
                    };
                    facts.push(RawFact {
                        head: ents[i].clone(),
                        relation: rel.into(),
                        tail: ents[j].clone(),
                        confidence: 0.65,
                        source_text: trimmed.chars().take(240).collect(),
                        method: "entity_cooccurrence".into(),
                        is_temporal: false,
                    });
                }
            }
        }
    }

    deduplicate_facts(facts, 120)
}

/// Optional LLM extraction path for ambiguous or complex documents.
pub async fn extract_facts_llm(text: &str, domain: &str, filename: &str, llm: &LLMRouter) -> Vec<RawFact> {
    if !llm.available() {
        return extract_facts_fast(text, domain);
    }
    let system = r#"Extract semantic triples from this personal document.
Respond ONLY with a JSON array:
[{"head":"entity","relation":"RELATION","tail":"value","confidence":0.8,"source_text":"sentence","is_temporal":false}]
Extract 8-30 meaningful facts. No markdown, no extra text."#;
    let preview: String = text.chars().take(6000).collect();
    let user = format!("Domain: {domain}\nFilename: {filename}\n\nContent:\n{preview}");

    if let Some(val) = llm.complete_json(system, &user, Some(2000)).await {
        if let Some(arr) = val.as_array() {
            let mut facts = Vec::new();
            for item in arr {
                let (Some(h), Some(r), Some(t)) = (
                    item["head"].as_str(),
                    item["relation"].as_str(),
                    item["tail"].as_str(),
                ) else {
                    continue;
                };
                facts.push(RawFact {
                    head: clean_entity(h),
                    relation: r.trim().to_uppercase().replace(' ', "_"),
                    tail: clean_entity(t),
                    confidence: item["confidence"].as_f64().unwrap_or(0.75).clamp(0.1, 1.0),
                    source_text: item["source_text"].as_str().unwrap_or("").chars().take(240).collect(),
                    method: "llm".into(),
                    is_temporal: item["is_temporal"].as_bool().unwrap_or(false),
                });
            }
            if !facts.is_empty() {
                return deduplicate_facts(facts, 100);
            }
        }
    }
    extract_facts_fast(text, domain)
}

fn clean_entity(raw: &str) -> String {
    raw.trim()
        .trim_matches(|c: char| matches!(c, ':' | '-' | ',' | '.' | ';' | '"' | '\''))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(120)
        .collect()
}

fn deduplicate_facts(facts: Vec<RawFact>, max: usize) -> Vec<RawFact> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for f in facts {
        if f.head.is_empty() || f.tail.is_empty() || f.head.eq_ignore_ascii_case(&f.tail) {
            continue;
        }
        let key = format!("{}|{}|{}", f.head.to_lowercase(), f.relation, f.tail.to_lowercase());
        if seen.insert(key) {
            out.push(f);
            if out.len() >= max {
                break;
            }
        }
    }
    out
}
