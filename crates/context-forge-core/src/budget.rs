use crate::model::{
    BaselineComparison, BudgetBreakdown, BudgetRecommendation, BundleFileItem, FileEntry, FileRole,
    SplitBundlePlan, SplitBundlePlanPart, TokenizerMode,
};
use crate::tokenizer::count_tokens;

#[allow(clippy::too_many_arguments)]
pub fn compute_budget_breakdown(
    total_artifact: &str,
    file_content_bytes: usize,
    content_tokens: usize,
    selected_file_count: usize,
    budget_tokens: usize,
    tokenizer_mode: TokenizerMode,
) -> BudgetBreakdown {
    let total_bytes = total_artifact.len();
    let overhead_bytes = total_bytes.saturating_sub(file_content_bytes);
    let total_chars = total_artifact.chars().count();
    let estimated_tokens = count_tokens(total_artifact, tokenizer_mode);
    let overhead_tokens = estimated_tokens.saturating_sub(content_tokens);
    let over_budget = budget_tokens > 0 && estimated_tokens > budget_tokens;
    let utilization_pct = if budget_tokens > 0 {
        ((estimated_tokens as f64 / budget_tokens as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    BudgetBreakdown {
        file_content_bytes,
        overhead_bytes,
        total_bytes,
        total_chars,
        estimated_tokens,
        content_tokens,
        overhead_tokens,
        budget_tokens,
        over_budget,
        utilization_pct,
        tokenizer_mode,
        tokenizer_label: tokenizer_mode.label().to_string(),
        is_approximate: !tokenizer_mode.is_exact_for_family(),
        selected_file_count,
    }
}

pub fn build_recommendations(
    budget: &BudgetBreakdown,
    ordered_files: &[BundleFileItem],
    entry_lookup: &std::collections::HashMap<String, &FileEntry>,
) -> Vec<BudgetRecommendation> {
    if !budget.over_budget {
        return Vec::new();
    }

    let mut recs = Vec::new();
    let excess = budget.estimated_tokens.saturating_sub(budget.budget_tokens);

    // 1. Largest files
    let mut by_size = ordered_files.to_vec();
    by_size.sort_by_key(|a| std::cmp::Reverse(a.exported_bytes));
    let mut largest_paths = Vec::new();
    let mut largest_tokens = 0usize;
    for f in by_size.iter().take(5) {
        let est = f.exported_bytes.div_ceil(4);
        largest_paths.push(f.rel_path.clone());
        largest_tokens += est;
        if largest_tokens >= excess {
            break;
        }
    }
    if !largest_paths.is_empty() {
        recs.push(BudgetRecommendation {
            id: "exclude-largest".to_string(),
            kind: "exclude_paths".to_string(),
            title: format!("Exclude {} largest file(s)", largest_paths.len()),
            description: format!(
                "Removes the largest selected files to reclaim roughly ~{largest_tokens} estimated tokens."
            ),
            potential_token_reduction: largest_tokens,
            target_paths: largest_paths,
        });
    }

    // 2. Lockfiles & generated/large config files
    let generated_paths: Vec<String> = ordered_files
        .iter()
        .filter(|f| {
            let lower = f.rel_path.to_lowercase();
            lower.ends_with(".lock")
                || lower.ends_with("package-lock.json")
                || lower.ends_with("pnpm-lock.yaml")
                || lower.ends_with("yarn.lock")
                || lower.ends_with(".generated.ts")
                || lower.ends_with(".g.dart")
                || lower.contains("/generated/")
                || lower.ends_with(".snap")
        })
        .map(|f| f.rel_path.clone())
        .collect();
    if !generated_paths.is_empty() {
        let saved: usize = ordered_files
            .iter()
            .filter(|f| generated_paths.contains(&f.rel_path))
            .map(|f| f.exported_bytes.div_ceil(4))
            .sum();
        recs.push(BudgetRecommendation {
            id: "exclude-generated".to_string(),
            kind: "exclude_paths".to_string(),
            title: format!("Exclude {} lock/generated file(s)", generated_paths.len()),
            description: format!(
                "Lockfiles and generated outputs add noise and cost roughly ~{saved} estimated tokens."
            ),
            potential_token_reduction: saved,
            target_paths: generated_paths,
        });
    }

    // 3. Test files
    let test_paths: Vec<String> = ordered_files
        .iter()
        .filter(|f| {
            entry_lookup
                .get(&f.rel_path)
                .map(|e| e.role == FileRole::Test)
                .unwrap_or(false)
        })
        .map(|f| f.rel_path.clone())
        .collect();
    if !test_paths.is_empty() {
        let saved: usize = ordered_files
            .iter()
            .filter(|f| test_paths.contains(&f.rel_path))
            .map(|f| f.exported_bytes.div_ceil(4))
            .sum();
        recs.push(BudgetRecommendation {
            id: "exclude-tests".to_string(),
            kind: "exclude_paths".to_string(),
            title: format!("Exclude {} test file(s)", test_paths.len()),
            description: format!(
                "If tests are not needed for this prompt, excluding them frees ~{saved} estimated tokens."
            ),
            potential_token_reduction: saved,
            target_paths: test_paths,
        });
    }

    // 4. Split bundle recommendation
    recs.push(BudgetRecommendation {
        id: "split-bundles".to_string(),
        kind: "split_bundles".to_string(),
        title: "Split into numbered bundles".to_string(),
        description: "Keep all selected files with zero omissions by partitioning into deterministic budget-sized parts.".to_string(),
        potential_token_reduction: excess,
        target_paths: Vec::new(),
    });

    recs
}

pub fn compute_baseline_comparison(
    all_eligible_files: &[FileEntry],
    budget: &BudgetBreakdown,
) -> BaselineComparison {
    let all_eligible_bytes: u64 = all_eligible_files.iter().map(|f| f.size_bytes).sum();
    let all_eligible_approx_tokens: usize =
        all_eligible_files.iter().map(|f| f.approx_tokens).sum();

    BaselineComparison {
        all_eligible_file_count: all_eligible_files.len(),
        all_eligible_bytes,
        all_eligible_approx_tokens,
        selected_file_count: budget.selected_file_count,
        selected_bytes: budget.total_bytes,
        selected_tokens: budget.estimated_tokens,
        byte_difference: (all_eligible_bytes as i64) - (budget.total_bytes as i64),
        approx_token_difference: (all_eligible_approx_tokens as i64)
            - (budget.estimated_tokens as i64),
        note: "Compares measured export bytes/tokens against raw eligible repository text (excluding overhead). Token counts are estimates, not provider billing guarantees.".to_string(),
    }
}

/// Deterministic bin-packing plan that preserves every selected file without omission or duplication.
pub fn plan_split_bundles(
    ordered_files: &[BundleFileItem],
    budget_tokens: usize,
    per_part_overhead_tokens: usize,
) -> SplitBundlePlan {
    let effective_budget = budget_tokens.max(512);
    let available = effective_budget
        .saturating_sub(per_part_overhead_tokens)
        .max(256);

    let mut raw_parts: Vec<(Vec<String>, usize, usize)> = Vec::new();
    let mut oversized_files = Vec::new();

    let mut cur_paths: Vec<String> = Vec::new();
    let mut cur_tokens = 0usize;
    let mut cur_bytes = 0usize;

    for f in ordered_files {
        // Reserve modest per-file formatting overhead (~24 tokens)
        let f_tokens = f.exported_bytes.div_ceil(4) + 24;
        if f_tokens > available {
            oversized_files.push(f.rel_path.clone());
            // Flush current batch first to preserve deterministic order
            if !cur_paths.is_empty() {
                raw_parts.push((std::mem::take(&mut cur_paths), cur_tokens, cur_bytes));
                cur_tokens = 0;
                cur_bytes = 0;
            }
            raw_parts.push((vec![f.rel_path.clone()], f_tokens, f.exported_bytes));
            continue;
        }

        if !cur_paths.is_empty() && cur_tokens + f_tokens > available {
            raw_parts.push((std::mem::take(&mut cur_paths), cur_tokens, cur_bytes));
            cur_tokens = 0;
            cur_bytes = 0;
        }

        cur_paths.push(f.rel_path.clone());
        cur_tokens += f_tokens;
        cur_bytes += f.exported_bytes;
    }

    if !cur_paths.is_empty() {
        raw_parts.push((cur_paths, cur_tokens, cur_bytes));
    }

    let total_parts = raw_parts.len();
    let parts = raw_parts
        .into_iter()
        .enumerate()
        .map(
            |(idx, (file_paths, estimated_tokens, total_bytes))| SplitBundlePlanPart {
                part_number: idx + 1,
                total_parts,
                file_paths,
                estimated_tokens: estimated_tokens + per_part_overhead_tokens,
                total_bytes,
            },
        )
        .collect();

    SplitBundlePlan {
        budget_tokens: effective_budget,
        total_parts,
        parts,
        oversized_files,
    }
}
