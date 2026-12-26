use strsim::jaro_winkler;

use crate::db::models::GraphNode;

/// Cross-domain fuzzy entity linker.
/// Matches extracted entity labels against ALL existing rooms for this user
/// so entities like "CyberNexus" in Projects and "CyberNexus Inc" in Finance link naturally!
pub fn resolve_entity_id(
    user_id: &str,
    label: &str,
    domain: &str,
    existing_nodes: &[GraphNode],
) -> String {
    let label_lower = label.trim().to_lowercase();
    if label_lower.is_empty() {
        return make_node_id(user_id, label, domain);
    }

    // 1. Exact case-insensitive match (preferring same domain)
    if let Some(n) = existing_nodes
        .iter()
        .find(|n| n.node_type == "room" && n.domain == domain && n.label.to_lowercase() == label_lower)
    {
        return n.id.clone();
    }
    if let Some(n) = existing_nodes
        .iter()
        .find(|n| n.node_type == "room" && n.label.to_lowercase() == label_lower)
    {
        return n.id.clone();
    }

    // 2. Substring match for meaningful labels (> 4 chars)
    if label_lower.len() > 4 {
        if let Some(n) = existing_nodes.iter().find(|n| {
            if n.node_type != "room" {
                return false;
            }
            let el = n.label.to_lowercase();
            el.len() > 4 && (el.contains(&label_lower) || label_lower.contains(&el))
        }) {
            return n.id.clone();
        }
    }

    // 3. Fuzzy match (Jaro-Winkler >= 0.89)
    let mut best: Option<(&str, f64)> = None;
    for n in existing_nodes.iter().filter(|n| n.node_type == "room") {
        let score = jaro_winkler(&label_lower, &n.label.to_lowercase());
        if score >= 0.89 && best.map_or(true, |(_, bs)| score > bs) {
            best = Some((n.id.as_str(), score));
        }
    }
    if let Some((id, _)) = best {
        return id.to_string();
    }

    make_node_id(user_id, label, domain)
}

pub fn make_node_id(user_id: &str, label: &str, domain: &str) -> String {
    let mut slug = String::with_capacity(48);
    let mut last_dash = false;
    for ch in label.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
        if slug.len() >= 44 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    let short_user = &user_id[..user_id.len().min(8)];
    format!("{short_user}:{domain}-{slug}")
}
