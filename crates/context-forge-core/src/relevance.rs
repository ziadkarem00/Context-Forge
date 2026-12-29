use crate::model::{FileEntry, FileRole, OrderingStrategy, RelevanceExplanation};

/// Deterministic heuristic relevance scoring (offline, transparent, no AI claims).
pub fn score_relevance(
    entry: &FileEntry,
    query: &str,
    content_preview: Option<&str>,
) -> RelevanceExplanation {
    let trimmed = query.trim().to_lowercase();
    if trimmed.is_empty() {
        return RelevanceExplanation {
            rel_path: entry.rel_path.clone(),
            score: 0.0,
            reasons: vec!["No task/topic query provided; using path tie-breaker".to_string()],
        };
    }

    let terms: Vec<&str> = trimmed
        .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
        .filter(|t| t.len() >= 2)
        .collect();

    let mut score = 0.0_f64;
    let mut reasons = Vec::new();
    let lower_path = entry.rel_path.to_lowercase();
    let lower_name = entry.name.to_lowercase();

    for term in &terms {
        if lower_name.contains(term) {
            score += 6.0;
            reasons.push(format!("Filename matches `{term}` (+6)"));
        } else if lower_path.contains(term) {
            score += 3.0;
            reasons.push(format!("Path matches `{term}` (+3)"));
        }
    }

    if let Some(content) = content_preview {
        let lower_content = content.to_lowercase();
        let mut content_hits = 0usize;
        for term in &terms {
            let count = lower_content.matches(term).count().min(8);
            if count > 0 {
                content_hits += count;
                score += (count as f64) * 1.25;
            }
        }
        if content_hits > 0 {
            reasons.push(format!(
                "Content term matches: {content_hits} (capped per term)"
            ));
        }
    }

    // Entry point & architecture hints
    if matches!(
        lower_name.as_str(),
        "main.rs"
            | "lib.rs"
            | "mod.rs"
            | "index.ts"
            | "index.tsx"
            | "app.tsx"
            | "main.py"
            | "__init__.py"
            | "main.dart"
            | "main.go"
            | "cargo.toml"
            | "package.json"
            | "pyproject.toml"
    ) {
        score += 1.5;
        reasons.push("Entry-point or manifest file (+1.5)".to_string());
    }

    if entry.role == FileRole::Doc && lower_name.starts_with("readme") {
        score += 1.5;
        reasons.push("README documentation (+1.5)".to_string());
    }

    if entry.git_status.is_some() {
        score += 1.0;
        reasons.push("Modified in Git working tree (+1)".to_string());
    }

    if reasons.is_empty() {
        reasons.push("No direct keyword match (heuristic fallback)".to_string());
    }

    RelevanceExplanation {
        rel_path: entry.rel_path.clone(),
        score: (score * 100.0).round() / 100.0,
        reasons,
    }
}

pub fn sort_entries(
    items: &mut [(FileEntry, Option<RelevanceExplanation>)],
    ordering: OrderingStrategy,
) {
    items.sort_by(|(a, ra), (b, rb)| match ordering {
        OrderingStrategy::Path => a.rel_path.cmp(&b.rel_path),
        OrderingStrategy::Language => a
            .language
            .display_name()
            .cmp(b.language.display_name())
            .then_with(|| a.rel_path.cmp(&b.rel_path)),
        OrderingStrategy::SizeAsc => a
            .size_bytes
            .cmp(&b.size_bytes)
            .then_with(|| a.rel_path.cmp(&b.rel_path)),
        OrderingStrategy::SizeDesc => b
            .size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.rel_path.cmp(&b.rel_path)),
        OrderingStrategy::Relevance => {
            let sa = ra.as_ref().map(|r| r.score).unwrap_or(0.0);
            let sb = rb.as_ref().map(|r| r.score).unwrap_or(0.0);
            sb.partial_cmp(&sa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.rel_path.cmp(&b.rel_path))
        }
    });
}
