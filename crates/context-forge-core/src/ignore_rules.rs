use std::fs;
use std::path::Path;

use globset::{GlobBuilder, GlobMatcher};

use crate::model::{ExclusionCategory, ExclusionInfo};

const DEFAULT_EXCLUDED_DIRS: &[&str] = &[
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".output",
    ".svelte-kit",
    ".turbo",
    ".parcel-cache",
    ".cache",
    ".gradle",
    ".dart_tool",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    "__pycache__",
    ".venv",
    "venv",
    ".tox",
    "vendor",
    "coverage",
    ".coverage",
    "pods",
    "deriveddata",
    ".idea",
    ".vs",
    "bin",
    "obj",
];

const ARCHIVE_MEDIA_EXTS: &[&str] = &[
    // Images
    "png",
    "jpg",
    "jpeg",
    "gif",
    "webp",
    "bmp",
    "ico",
    "icns",
    "tiff",
    "tif",
    "psd",
    "ai",
    "heic",
    "avif", // Audio / Video
    "mp3",
    "wav",
    "flac",
    "ogg",
    "m4a",
    "aac",
    "mp4",
    "mkv",
    "mov",
    "avi",
    "webm",
    "wmv",
    // Archives / packages
    "zip",
    "tar",
    "gz",
    "tgz",
    "bz2",
    "xz",
    "7z",
    "rar",
    "jar",
    "war",
    "whl",
    "nupkg",
    "apk",
    "ipa",
    "dmg",
    "iso",
    "msi",
    "deb",
    "rpm", // Compiled / DB / fonts / office binaries
    "exe",
    "dll",
    "so",
    "dylib",
    "a",
    "lib",
    "o",
    "obj",
    "class",
    "pyc",
    "pyo",
    "wasm",
    "pdb",
    "sqlite",
    "sqlite3",
    "db",
    "woff",
    "woff2",
    "ttf",
    "otf",
    "eot",
    "pdf",
    "doc",
    "docx",
    "xls",
    "xlsx",
    "ppt",
    "pptx",
    "parquet",
    "feather",
    "arrow",
    "npy",
    "npz",
    "pt",
    "pth",
    "onnx",
    "safetensors",
    "gguf",
    "bin",
];

#[derive(Debug, Clone)]
struct CompiledIgnoreRule {
    negated: bool,
    dir_only: bool,
    matcher: GlobMatcher,
    pattern_display: String,
    source_label: String,
}

#[derive(Debug, Clone)]
pub struct GitignoreScope {
    /// Directory relative to workspace root ("" for root .gitignore).
    base_dir_posix: String,
    rules: Vec<CompiledIgnoreRule>,
}

impl GitignoreScope {
    pub fn load_from_dir(dir_abs: &Path, base_dir_posix: &str) -> Option<Self> {
        let gitignore_path = dir_abs.join(".gitignore");
        let content = fs::read_to_string(&gitignore_path).ok()?;
        let source_label = if base_dir_posix.is_empty() {
            ".gitignore".to_string()
        } else {
            format!("{base_dir_posix}/.gitignore")
        };
        let mut rules = Vec::new();
        for (idx, raw_line) in content.lines().enumerate() {
            if let Some(rule) = parse_gitignore_line(raw_line, &source_label, idx + 1) {
                rules.push(rule);
            }
        }
        if rules.is_empty() {
            None
        } else {
            Some(Self {
                base_dir_posix: base_dir_posix.to_string(),
                rules,
            })
        }
    }

    /// Evaluate all rules in this scope against `rel_path` (workspace-relative POSIX path).
    /// Returns `Some((is_ignored, rule_display, source_label))` if at least one rule matched.
    fn evaluate(&self, rel_path: &str, is_dir: bool) -> Option<(bool, String, String)> {
        let scoped_rel = if self.base_dir_posix.is_empty() {
            rel_path
        } else {
            let prefix = format!("{}/", self.base_dir_posix);
            rel_path.strip_prefix(&prefix)?
        };
        let file_name = scoped_rel.rsplit('/').next().unwrap_or(scoped_rel);

        let mut decision: Option<(bool, String, String)> = None;
        for rule in &self.rules {
            if rule.dir_only && !is_dir {
                continue;
            }
            let matched = rule.matcher.is_match(scoped_rel) || rule.matcher.is_match(file_name);
            if matched {
                decision = Some((
                    !rule.negated,
                    rule.pattern_display.clone(),
                    rule.source_label.clone(),
                ));
            }
        }
        decision
    }
}

fn parse_gitignore_line(
    raw_line: &str,
    source_file: &str,
    line_no: usize,
) -> Option<CompiledIgnoreRule> {
    // Strip trailing unescaped spaces
    let mut line = raw_line.trim_end_matches('\r');
    if line.trim().is_empty() {
        return None;
    }
    if line.starts_with('#') {
        return None;
    }
    while line.ends_with(' ') && !line.ends_with("\\ ") {
        line = &line[..line.len() - 1];
    }
    if line.is_empty() {
        return None;
    }

    let pattern_display = line.to_string();
    let mut negated = false;
    let mut pat = line;

    if let Some(rest) = pat.strip_prefix('!') {
        negated = true;
        pat = rest;
    } else if let Some(rest) = pat.strip_prefix("\\#") {
        pat = &raw_line[1..];
        let _ = rest;
    } else if let Some(rest) = pat.strip_prefix("\\!") {
        pat = &raw_line[1..];
        let _ = rest;
    }

    let mut dir_only = false;
    if let Some(rest) = pat.strip_suffix('/') {
        dir_only = true;
        pat = rest;
    }

    if pat.is_empty() {
        return None;
    }

    let anchored = pat.contains('/');
    let normalized = pat.trim_start_matches('/');
    let glob_pattern = if anchored {
        normalized.to_string()
    } else {
        format!("**/{normalized}")
    };

    let glob = GlobBuilder::new(&glob_pattern)
        .literal_separator(true)
        .case_insensitive(cfg!(windows))
        .build()
        .ok()?;

    Some(CompiledIgnoreRule {
        negated,
        dir_only,
        matcher: glob.compile_matcher(),
        pattern_display,
        source_label: format!("{source_file}:{line_no}"),
    })
}

pub fn is_git_metadata_entry(name: &str, rel_path: &str) -> bool {
    let lower = name.to_lowercase();
    lower == ".git" || rel_path.starts_with(".git/") || rel_path.contains("/.git/")
}

pub fn check_default_dir_exclusion(name: &str) -> Option<ExclusionInfo> {
    let lower = name.to_lowercase();
    if DEFAULT_EXCLUDED_DIRS.contains(&lower.as_str()) {
        return Some(ExclusionInfo {
            category: ExclusionCategory::DefaultDir,
            reason: format!("Default excluded dependency/cache/build directory: {name}"),
            rule_source: Some("built-in:default_dirs".to_string()),
            overridable: true,
        });
    }
    None
}

pub fn check_archive_or_media(rel_path: &str) -> Option<ExclusionInfo> {
    let ext = Path::new(rel_path)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())?;
    if ARCHIVE_MEDIA_EXTS.contains(&ext.as_str()) {
        return Some(ExclusionInfo {
            category: ExclusionCategory::ArchiveOrMedia,
            reason: format!("Binary/archive/media file type (.{ext}) excluded by default"),
            rule_source: Some("built-in:binary_extensions".to_string()),
            overridable: false,
        });
    }
    None
}

pub fn check_minified_bundle(rel_path: &str) -> Option<ExclusionInfo> {
    let lower = rel_path.to_lowercase();
    if lower.ends_with(".min.js")
        || lower.ends_with(".min.css")
        || lower.ends_with(".bundle.js")
        || lower.ends_with(".chunk.js")
        || lower.ends_with(".js.map")
        || lower.ends_with(".css.map")
    {
        return Some(ExclusionInfo {
            category: ExclusionCategory::MinifiedBundle,
            reason: "Minified bundle or source map excluded by default".to_string(),
            rule_source: Some("built-in:minified_bundles".to_string()),
            overridable: true,
        });
    }
    None
}

/// Evaluate stacked `.gitignore` scopes from root down to the entry's parent directory.
/// Later/deeper scopes override earlier scopes, and negated rules (`!pattern`) un-ignore entries.
pub fn evaluate_gitignore_stack(
    scopes: &[GitignoreScope],
    rel_path: &str,
    is_dir: bool,
) -> Option<ExclusionInfo> {
    let mut final_decision: Option<(bool, String, String)> = None;
    for scope in scopes {
        if let Some(decision) = scope.evaluate(rel_path, is_dir) {
            final_decision = Some(decision);
        }
    }
    if let Some((true, pattern, source)) = final_decision {
        Some(ExclusionInfo {
            category: ExclusionCategory::Gitignore,
            reason: format!("Ignored by pattern `{pattern}`"),
            rule_source: Some(source),
            overridable: true,
        })
    } else {
        None
    }
}

/// Compile user-supplied custom exclude glob patterns.
pub fn compile_custom_globs(patterns: &[String]) -> Vec<(String, GlobMatcher)> {
    let mut out = Vec::new();
    for raw in patterns {
        let p = raw.trim();
        if p.is_empty() {
            continue;
        }
        let glob_pat = if p.contains('/') {
            p.trim_start_matches('/').to_string()
        } else {
            format!("**/{p}")
        };
        if let Ok(g) = GlobBuilder::new(&glob_pat)
            .literal_separator(false)
            .case_insensitive(cfg!(windows))
            .build()
        {
            out.push((p.to_string(), g.compile_matcher()));
        }
    }
    out
}

pub fn check_custom_globs(
    matchers: &[(String, GlobMatcher)],
    rel_path: &str,
    name: &str,
) -> Option<ExclusionInfo> {
    for (pattern, matcher) in matchers {
        if matcher.is_match(rel_path) || matcher.is_match(name) {
            return Some(ExclusionInfo {
                category: ExclusionCategory::CustomGlob,
                reason: format!("Excluded by custom rule `{pattern}`"),
                rule_source: Some(format!("settings:custom_glob:{pattern}")),
                overridable: true,
            });
        }
    }
    None
}
