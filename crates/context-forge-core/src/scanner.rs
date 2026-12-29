use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, UNIX_EPOCH};

use chrono::Utc;
use rayon::prelude::*;
use sha2::{Digest, Sha256};

use crate::encoding::{DecodedText, decode_bytes_safely};
use crate::error::{ForgeError, ForgeResult};
use crate::git_info::inspect_git_status;
use crate::ignore_rules::{
    GitignoreScope, check_archive_or_media, check_custom_globs, check_default_dir_exclusion,
    check_minified_bundle, compile_custom_globs, evaluate_gitignore_stack, is_git_metadata_entry,
};
use crate::language::{detect_language, detect_role};
use crate::model::{
    ContentSearchMatch, ContentSearchResult, ExclusionCategory, ExclusionInfo, FileEntry,
    FileSnapshot, GitFileStatus, LanguageCategory, ScanOptions, ScanProgress, ScanReport,
    ScanStats, ScanWarning,
};
use crate::secrets::{check_secret_path, count_secret_findings};
use crate::security::{
    display_clean_path, is_symlink_or_reparse, resolve_within_root, to_relative_posix,
    validate_workspace_root,
};
use crate::tokenizer::estimate_tokens_from_bytes;

struct DiscoveredFile {
    abs_path: PathBuf,
    rel_path: String,
    name: String,
    size_bytes: u64,
    modified_unix_ms: Option<u64>,
    is_secret_path: bool,
    secret_exclusion: Option<ExclusionInfo>,
    git_status: Option<GitFileStatus>,
}

/// Scan a local directory strictly inside its canonical root without modifying any repository files.
pub fn scan_workspace<F>(
    raw_root: &Path,
    options: &ScanOptions,
    cancel: &AtomicBool,
    mut on_progress: F,
) -> ForgeResult<ScanReport>
where
    F: FnMut(ScanProgress),
{
    let start = Instant::now();
    let canonical_root = validate_workspace_root(raw_root)?;
    let root_name = canonical_root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| display_clean_path(&canonical_root));

    let (git_summary, git_statuses) = inspect_git_status(&canonical_root);
    let custom_matchers = compile_custom_globs(&options.custom_exclude_globs);

    let mut warnings: Vec<ScanWarning> = Vec::new();
    if let Some(ref w) = git_summary.warning {
        warnings.push(ScanWarning {
            rel_path: None,
            code: "git_warning".to_string(),
            message: w.clone(),
        });
    }

    let mut excluded: Vec<FileEntry> = Vec::new();
    let mut to_inspect: Vec<DiscoveredFile> = Vec::new();
    let mut total_entries_seen = 0usize;
    let mut truncated_by_entry_limit = false;

    // Iterative stack traversal (safe against extremely deep recursion)
    let mut dir_stack: Vec<(PathBuf, String, Vec<GitignoreScope>)> =
        vec![(canonical_root.clone(), String::new(), Vec::new())];

    while let Some((dir_abs, dir_rel, mut scopes)) = dir_stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return Err(ForgeError::Cancelled);
        }

        if options.respect_gitignore
            && let Some(scope) = GitignoreScope::load_from_dir(&dir_abs, &dir_rel)
        {
            scopes.push(scope);
        }

        let read_dir = match fs::read_dir(&dir_abs) {
            Ok(rd) => rd,
            Err(e) => {
                let rel_label = if dir_rel.is_empty() {
                    ".".to_string()
                } else {
                    dir_rel.clone()
                };
                warnings.push(ScanWarning {
                    rel_path: Some(rel_label.clone()),
                    code: "unreadable_dir".to_string(),
                    message: format!("Cannot read directory: {e}"),
                });
                excluded.push(make_excluded_entry(
                    &rel_label,
                    &dir_rel,
                    true,
                    0,
                    None,
                    false,
                    None,
                    ExclusionInfo {
                        category: ExclusionCategory::Unreadable,
                        reason: format!("Permission denied or unreadable directory: {e}"),
                        rule_source: None,
                        overridable: false,
                    },
                ));
                continue;
            }
        };

        let mut children: Vec<PathBuf> = Vec::new();
        for item in read_dir {
            match item {
                Ok(entry) => children.push(entry.path()),
                Err(e) => {
                    warnings.push(ScanWarning {
                        rel_path: if dir_rel.is_empty() {
                            None
                        } else {
                            Some(dir_rel.clone())
                        },
                        code: "unreadable_entry".to_string(),
                        message: format!("Failed to read directory entry: {e}"),
                    });
                }
            }
        }
        // Sort deterministically by filename
        children.sort();

        for child_path in children {
            if cancel.load(Ordering::Relaxed) {
                return Err(ForgeError::Cancelled);
            }
            if total_entries_seen >= options.max_total_entries {
                truncated_by_entry_limit = true;
                break;
            }
            total_entries_seen += 1;

            let name = child_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let rel_path = match to_relative_posix(&canonical_root, &child_path) {
                Some(r) => r,
                None => continue,
            };

            // Batch progress updates every 100 entries
            if total_entries_seen.is_multiple_of(100) {
                on_progress(ScanProgress {
                    scanned_entries: total_entries_seen,
                    eligible_files: to_inspect.len(),
                    excluded_entries: excluded.len(),
                    current_path: rel_path.clone(),
                    done: false,
                });
            }

            let meta = match fs::symlink_metadata(&child_path) {
                Ok(m) => m,
                Err(e) => {
                    excluded.push(make_excluded_entry(
                        &name,
                        &rel_path,
                        false,
                        0,
                        None,
                        false,
                        git_statuses.get(&rel_path).copied(),
                        ExclusionInfo {
                            category: ExclusionCategory::Unreadable,
                            reason: format!("Cannot read metadata: {e}"),
                            rule_source: None,
                            overridable: false,
                        },
                    ));
                    continue;
                }
            };

            let is_reparse = is_symlink_or_reparse(&child_path);
            if is_reparse && !options.follow_symlinks {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    meta.is_dir(),
                    meta.len(),
                    meta_modified_ms(&meta),
                    false,
                    None,
                    ExclusionInfo {
                        category: ExclusionCategory::SymlinkOrReparse,
                        reason: "Symlink, junction, or reparse point skipped for boundary safety"
                            .to_string(),
                        rule_source: Some("built-in:boundary_safety".to_string()),
                        overridable: false,
                    },
                ));
                continue;
            }

            // Always block .git metadata
            if is_git_metadata_entry(&name, &rel_path) {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    meta.is_dir(),
                    meta.len(),
                    meta_modified_ms(&meta),
                    false,
                    None,
                    ExclusionInfo {
                        category: ExclusionCategory::GitMetadata,
                        reason: "Git internal metadata directory/file excluded".to_string(),
                        rule_source: Some("built-in:git_metadata".to_string()),
                        overridable: false,
                    },
                ));
                continue;
            }

            let is_dir = meta.is_dir();

            // Optionally skip hidden dotfiles (other than .gitignore/.env which we still inspect for transparency)
            if !options.include_hidden
                && name.starts_with('.')
                && name != ".gitignore"
                && !name.starts_with(".env")
            {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    is_dir,
                    meta.len(),
                    meta_modified_ms(&meta),
                    false,
                    git_statuses.get(&rel_path).copied(),
                    ExclusionInfo {
                        category: ExclusionCategory::CustomGlob,
                        reason: "Hidden entry excluded by setting".to_string(),
                        rule_source: Some("settings:include_hidden=false".to_string()),
                        overridable: true,
                    },
                ));
                continue;
            }

            // Default directory exclusions
            if is_dir
                && options.exclude_default_dirs
                && let Some(ex) = check_default_dir_exclusion(&name)
            {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    true,
                    0,
                    meta_modified_ms(&meta),
                    false,
                    None,
                    ex,
                ));
                continue;
            }

            // Custom exclude globs
            if let Some(ex) = check_custom_globs(&custom_matchers, &rel_path, &name) {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    is_dir,
                    meta.len(),
                    meta_modified_ms(&meta),
                    false,
                    git_statuses.get(&rel_path).copied(),
                    ex,
                ));
                continue;
            }

            // Nested .gitignore evaluation
            if options.respect_gitignore
                && let Some(ex) = evaluate_gitignore_stack(&scopes, &rel_path, is_dir)
            {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    is_dir,
                    if is_dir { 0 } else { meta.len() },
                    meta_modified_ms(&meta),
                    check_secret_path(&rel_path).is_some(),
                    git_statuses.get(&rel_path).copied(),
                    ex,
                ));
                continue;
            }

            if is_dir {
                dir_stack.push((child_path, rel_path, scopes.clone()));
                continue;
            }

            let size_bytes = meta.len();
            let modified_unix_ms = meta_modified_ms(&meta);
            let git_status = git_statuses.get(&rel_path).copied();
            let secret_check = check_secret_path(&rel_path);
            let is_secret_path = secret_check.is_some();

            // Secret path check (never silently overridden)
            if options.exclude_secret_paths
                && let Some(ex) = secret_check.clone()
            {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    false,
                    size_bytes,
                    modified_unix_ms,
                    true,
                    git_status,
                    ex,
                ));
                continue;
            }

            // Minified bundles
            if let Some(ex) = check_minified_bundle(&rel_path) {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    false,
                    size_bytes,
                    modified_unix_ms,
                    is_secret_path,
                    git_status,
                    ex,
                ));
                continue;
            }

            // Known binary/archive/media extension
            if let Some(ex) = check_archive_or_media(&rel_path) {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    false,
                    size_bytes,
                    modified_unix_ms,
                    is_secret_path,
                    git_status,
                    ex,
                ));
                continue;
            }

            // Max file size limit
            if size_bytes > options.max_file_size_bytes {
                excluded.push(make_excluded_entry(
                    &name,
                    &rel_path,
                    false,
                    size_bytes,
                    modified_unix_ms,
                    is_secret_path,
                    git_status,
                    ExclusionInfo {
                        category: ExclusionCategory::SizeLimit,
                        reason: format!(
                            "Exceeds max file size limit ({} bytes > {} bytes)",
                            size_bytes, options.max_file_size_bytes
                        ),
                        rule_source: Some("settings:max_file_size_bytes".to_string()),
                        overridable: true,
                    },
                ));
                continue;
            }

            to_inspect.push(DiscoveredFile {
                abs_path: child_path,
                rel_path,
                name,
                size_bytes,
                modified_unix_ms,
                is_secret_path,
                secret_exclusion: secret_check,
                git_status,
            });
        }

        if truncated_by_entry_limit {
            warnings.push(ScanWarning {
                rel_path: None,
                code: "entry_limit_reached".to_string(),
                message: format!(
                    "Stopped scanning after reaching the configured limit of {} entries.",
                    options.max_total_entries
                ),
            });
            break;
        }
    }

    // Parallel bounded inspection of discovered text files (never keeps full file contents in memory)
    let inspected: Vec<InspectOutcome> = to_inspect
        .into_par_iter()
        .map(|item| {
            if cancel.load(Ordering::Relaxed) {
                return InspectOutcome::Excluded(Box::new(make_excluded_entry(
                    &item.name,
                    &item.rel_path,
                    false,
                    item.size_bytes,
                    item.modified_unix_ms,
                    item.is_secret_path,
                    item.git_status,
                    ExclusionInfo {
                        category: ExclusionCategory::Unreadable,
                        reason: "Scan cancelled".to_string(),
                        rule_source: None,
                        overridable: false,
                    },
                )));
            }
            inspect_file_entry(item)
        })
        .collect();

    if cancel.load(Ordering::Relaxed) {
        return Err(ForgeError::Cancelled);
    }

    let mut files: Vec<FileEntry> = Vec::new();
    for res in inspected {
        match res {
            InspectOutcome::Eligible(f) => files.push(*f),
            InspectOutcome::Excluded(ex) => excluded.push(*ex),
        }
    }

    files.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    excluded.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));

    // Compute stats deterministically
    let mut exclusion_breakdown: BTreeMap<String, usize> = BTreeMap::new();
    for ex in &excluded {
        if let Some(ref info) = ex.exclusion {
            let key = serde_json::to_value(info.category)
                .ok()
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_else(|| "other".to_string());
            *exclusion_breakdown.entry(key).or_insert(0) += 1;
        }
    }

    let mut language_breakdown: BTreeMap<String, usize> = BTreeMap::new();
    let mut eligible_total_bytes = 0u64;
    let mut snap_hasher = Sha256::new();
    for f in &files {
        eligible_total_bytes += f.size_bytes;
        *language_breakdown
            .entry(f.language.display_name().to_string())
            .or_insert(0) += 1;
        snap_hasher.update(f.rel_path.as_bytes());
        snap_hasher.update(b":");
        if let Some(ref h) = f.snapshot.content_sha256 {
            snap_hasher.update(h.as_bytes());
        }
        snap_hasher.update(b";");
    }

    let duration_ms = start.elapsed().as_millis() as u64;
    let files_per_sec = if duration_ms > 0 {
        ((files.len() + excluded.len()) as f64 / (duration_ms as f64 / 1000.0) * 10.0).round()
            / 10.0
    } else {
        (files.len() + excluded.len()) as f64
    };

    let snapshot_id = hex::encode(snap_hasher.finalize())[..16].to_string();

    on_progress(ScanProgress {
        scanned_entries: total_entries_seen,
        eligible_files: files.len(),
        excluded_entries: excluded.len(),
        current_path: String::new(),
        done: true,
    });

    Ok(ScanReport {
        root_name,
        root_path: display_clean_path(&canonical_root),
        scanned_at_iso: Utc::now().to_rfc3339(),
        stats: ScanStats {
            total_entries_seen,
            eligible_file_count: files.len(),
            excluded_count: excluded.len(),
            eligible_total_bytes,
            duration_ms,
            files_per_sec,
            exclusion_breakdown,
            language_breakdown,
            truncated_by_entry_limit,
        },
        files,
        excluded,
        warnings,
        git: git_summary,
        snapshot_id,
    })
}

enum InspectOutcome {
    Eligible(Box<FileEntry>),
    Excluded(Box<FileEntry>),
}

fn inspect_file_entry(item: DiscoveredFile) -> InspectOutcome {
    let bytes = match fs::read(&item.abs_path) {
        Ok(b) => b,
        Err(e) => {
            return InspectOutcome::Excluded(Box::new(make_excluded_entry(
                &item.name,
                &item.rel_path,
                false,
                item.size_bytes,
                item.modified_unix_ms,
                item.is_secret_path,
                item.git_status,
                ExclusionInfo {
                    category: ExclusionCategory::Unreadable,
                    reason: format!("Permission denied or read error: {e}"),
                    rule_source: None,
                    overridable: false,
                },
            )));
        }
    };

    match decode_bytes_safely(&bytes) {
        DecodedText::Binary { reason } => InspectOutcome::Excluded(Box::new(make_excluded_entry(
            &item.name,
            &item.rel_path,
            false,
            item.size_bytes,
            item.modified_unix_ms,
            item.is_secret_path,
            item.git_status,
            ExclusionInfo {
                category: ExclusionCategory::Binary,
                reason,
                rule_source: Some("built-in:binary_detector".to_string()),
                overridable: false,
            },
        ))),
        DecodedText::UnsupportedEncoding { reason } => {
            InspectOutcome::Excluded(Box::new(make_excluded_entry(
                &item.name,
                &item.rel_path,
                false,
                item.size_bytes,
                item.modified_unix_ms,
                item.is_secret_path,
                item.git_status,
                ExclusionInfo {
                    category: ExclusionCategory::UnsupportedEncoding,
                    reason,
                    rule_source: Some("built-in:encoding_detector".to_string()),
                    overridable: false,
                },
            )))
        }
        DecodedText::Text {
            content,
            encoding,
            line_count,
        } => {
            let content_sha256 = hex::encode(Sha256::digest(&bytes));
            let secret_finding_count = count_secret_findings(&item.rel_path, &content);
            let language = detect_language(&item.rel_path);
            let role = detect_role(&item.rel_path, language);
            let extension = Path::new(&item.rel_path)
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase());
            let approx_tokens = estimate_tokens_from_bytes(content.len() as u64);

            InspectOutcome::Eligible(Box::new(FileEntry {
                rel_path: item.rel_path,
                name: item.name,
                extension,
                language,
                role,
                size_bytes: bytes.len() as u64,
                modified_unix_ms: item.modified_unix_ms,
                encoding: Some(encoding),
                line_count: Some(line_count),
                is_dir: false,
                is_eligible: true,
                is_secret_path: item.is_secret_path,
                secret_finding_count,
                exclusion: item.secret_exclusion,
                git_status: item.git_status,
                snapshot: FileSnapshot {
                    size_bytes: bytes.len() as u64,
                    modified_unix_ms: item.modified_unix_ms,
                    content_sha256: Some(content_sha256),
                },
                approx_tokens,
            }))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn make_excluded_entry(
    name: &str,
    rel_path: &str,
    is_dir: bool,
    size_bytes: u64,
    modified_unix_ms: Option<u64>,
    is_secret_path: bool,
    git_status: Option<GitFileStatus>,
    exclusion: ExclusionInfo,
) -> FileEntry {
    let language = if is_dir {
        LanguageCategory::OtherText
    } else {
        detect_language(rel_path)
    };
    let role = detect_role(rel_path, language);
    let extension = if is_dir {
        None
    } else {
        Path::new(rel_path)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
    };
    FileEntry {
        rel_path: rel_path.to_string(),
        name: name.to_string(),
        extension,
        language,
        role,
        size_bytes,
        modified_unix_ms,
        encoding: None,
        line_count: None,
        is_dir,
        is_eligible: false,
        is_secret_path,
        secret_finding_count: 0,
        exclusion: Some(exclusion),
        git_status,
        snapshot: FileSnapshot {
            size_bytes,
            modified_unix_ms,
            content_sha256: None,
        },
        approx_tokens: 0,
    }
}

fn meta_modified_ms(meta: &fs::Metadata) -> Option<u64> {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
}

/// Bounded, cancellable local content search strictly inside the validated workspace root.
pub fn search_file_contents(
    raw_root: &Path,
    eligible_paths: &[String],
    query: &str,
    max_matches: usize,
    max_files: usize,
    cancel: &AtomicBool,
) -> ForgeResult<ContentSearchResult> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Ok(ContentSearchResult {
            query: String::new(),
            matches: Vec::new(),
            files_searched: 0,
            truncated: false,
            warning: None,
        });
    }

    let canonical_root = validate_workspace_root(raw_root)?;
    let mut matches = Vec::new();
    let mut files_searched = 0usize;
    let mut truncated = false;

    for rel in eligible_paths {
        if cancel.load(Ordering::Relaxed) {
            return Err(ForgeError::Cancelled);
        }
        if files_searched >= max_files || matches.len() >= max_matches {
            truncated = true;
            break;
        }
        let Ok(abs) = resolve_within_root(&canonical_root, rel, false) else {
            continue;
        };
        let Ok(bytes) = fs::read(&abs) else {
            continue;
        };
        let DecodedText::Text { content, .. } = decode_bytes_safely(&bytes) else {
            continue;
        };
        files_searched += 1;

        for (idx, line) in content.lines().enumerate() {
            if line.to_lowercase().contains(&needle) {
                let preview: String = line.trim().chars().take(160).collect();
                matches.push(ContentSearchMatch {
                    rel_path: rel.clone(),
                    line_number: idx + 1,
                    preview,
                });
                if matches.len() >= max_matches {
                    truncated = true;
                    break;
                }
            }
        }
    }

    let warning = if truncated {
        Some(format!(
            "Search capped at {max_matches} matches / {max_files} files for responsiveness."
        ))
    } else {
        None
    };

    Ok(ContentSearchResult {
        query: query.to_string(),
        matches,
        files_searched,
        truncated,
        warning,
    })
}

/// Helper map from relative path to FileEntry for fast lookups.
pub fn index_scan_report(report: &ScanReport) -> HashMap<String, &FileEntry> {
    let mut map = HashMap::with_capacity(report.files.len() + report.excluded.len());
    for f in &report.files {
        map.insert(f.rel_path.clone(), f);
    }
    for e in &report.excluded {
        map.insert(e.rel_path.clone(), e);
    }
    map
}
