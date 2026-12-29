use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const EXPORT_SCHEMA_VERSION: u32 = 1;
pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageCategory {
    Rust,
    TypeScript,
    JavaScript,
    Python,
    Dart,
    Go,
    C,
    Cpp,
    CSharp,
    Java,
    Kotlin,
    Swift,
    Ruby,
    Php,
    Sql,
    Shell,
    Html,
    Css,
    Json,
    Yaml,
    Toml,
    Xml,
    Markdown,
    OtherText,
}

impl LanguageCategory {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::TypeScript => "TypeScript",
            Self::JavaScript => "JavaScript",
            Self::Python => "Python",
            Self::Dart => "Dart",
            Self::Go => "Go",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::CSharp => "C#",
            Self::Java => "Java",
            Self::Kotlin => "Kotlin",
            Self::Swift => "Swift",
            Self::Ruby => "Ruby",
            Self::Php => "PHP",
            Self::Sql => "SQL",
            Self::Shell => "Shell",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Json => "JSON",
            Self::Yaml => "YAML",
            Self::Toml => "TOML",
            Self::Xml => "XML",
            Self::Markdown => "Markdown",
            Self::OtherText => "Text",
        }
    }

    pub fn fence_tag(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::TypeScript => "typescript",
            Self::JavaScript => "javascript",
            Self::Python => "python",
            Self::Dart => "dart",
            Self::Go => "go",
            Self::C => "c",
            Self::Cpp => "cpp",
            Self::CSharp => "csharp",
            Self::Java => "java",
            Self::Kotlin => "kotlin",
            Self::Swift => "swift",
            Self::Ruby => "ruby",
            Self::Php => "php",
            Self::Sql => "sql",
            Self::Shell => "sh",
            Self::Html => "html",
            Self::Css => "css",
            Self::Json => "json",
            Self::Yaml => "yaml",
            Self::Toml => "toml",
            Self::Xml => "xml",
            Self::Markdown => "markdown",
            Self::OtherText => "text",
        }
    }

    pub fn is_source_code(self) -> bool {
        matches!(
            self,
            Self::Rust
                | Self::TypeScript
                | Self::JavaScript
                | Self::Python
                | Self::Dart
                | Self::Go
                | Self::C
                | Self::Cpp
                | Self::CSharp
                | Self::Java
                | Self::Kotlin
                | Self::Swift
                | Self::Ruby
                | Self::Php
                | Self::Sql
                | Self::Shell
                | Self::Html
                | Self::Css
        )
    }

    pub fn is_config(self) -> bool {
        matches!(self, Self::Json | Self::Yaml | Self::Toml | Self::Xml)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExclusionCategory {
    GitMetadata,
    DefaultDir,
    Gitignore,
    CustomGlob,
    SecretPath,
    Binary,
    UnsupportedEncoding,
    SizeLimit,
    SymlinkOrReparse,
    Unreadable,
    ArchiveOrMedia,
    MinifiedBundle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExclusionInfo {
    pub category: ExclusionCategory,
    pub reason: String,
    pub rule_source: Option<String>,
    pub overridable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileRole {
    Source,
    Test,
    Doc,
    Config,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitFileStatus {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    Staged,
    StagedAndModified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSnapshot {
    pub size_bytes: u64,
    pub modified_unix_ms: Option<u64>,
    pub content_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    /// Relative POSIX-style path from workspace root (never absolute).
    pub rel_path: String,
    pub name: String,
    pub extension: Option<String>,
    pub language: LanguageCategory,
    pub role: FileRole,
    pub size_bytes: u64,
    pub modified_unix_ms: Option<u64>,
    pub encoding: Option<String>,
    pub line_count: Option<usize>,
    pub is_dir: bool,
    pub is_eligible: bool,
    pub is_secret_path: bool,
    pub secret_finding_count: usize,
    pub exclusion: Option<ExclusionInfo>,
    pub git_status: Option<GitFileStatus>,
    pub snapshot: FileSnapshot,
    /// Approximate token estimate for the raw file content (heuristic chars/4 during scan).
    pub approx_tokens: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanWarning {
    pub rel_path: Option<String>,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub scanned_entries: usize,
    pub eligible_files: usize,
    pub excluded_entries: usize,
    pub current_path: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanOptions {
    pub max_file_size_bytes: u64,
    pub max_total_entries: usize,
    pub respect_gitignore: bool,
    pub exclude_default_dirs: bool,
    pub exclude_secret_paths: bool,
    pub custom_exclude_globs: Vec<String>,
    pub include_hidden: bool,
    pub follow_symlinks: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            max_file_size_bytes: 2 * 1024 * 1024, // 2 MiB
            max_total_entries: 50_000,
            respect_gitignore: true,
            exclude_default_dirs: true,
            exclude_secret_paths: true,
            custom_exclude_globs: Vec::new(),
            include_hidden: true,
            follow_symlinks: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStats {
    pub total_entries_seen: usize,
    pub eligible_file_count: usize,
    pub excluded_count: usize,
    pub eligible_total_bytes: u64,
    pub duration_ms: u64,
    pub files_per_sec: f64,
    pub exclusion_breakdown: BTreeMap<String, usize>,
    pub language_breakdown: BTreeMap<String, usize>,
    pub truncated_by_entry_limit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitSummary {
    pub is_git_repo: bool,
    pub branch: Option<String>,
    pub head_short: Option<String>,
    pub changed_count: usize,
    pub staged_count: usize,
    pub unstaged_count: usize,
    pub untracked_count: usize,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub root_name: String,
    pub root_path: String,
    pub scanned_at_iso: String,
    pub files: Vec<FileEntry>,
    pub excluded: Vec<FileEntry>,
    pub warnings: Vec<ScanWarning>,
    pub stats: ScanStats,
    pub git: GitSummary,
    pub snapshot_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Markdown,
    Xml,
    Json,
    PlainText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentMode {
    TreeAndContents,
    ContentsOnly,
    TreeOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderingStrategy {
    Path,
    Language,
    SizeAsc,
    SizeDesc,
    Relevance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenizerMode {
    Cl100kBase,
    O200kBase,
    HeuristicCharsDiv4,
}

impl TokenizerMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cl100kBase => "cl100k_base (offline BPE; approximate for non-OpenAI models)",
            Self::O200kBase => "o200k_base (offline BPE; approximate for non-OpenAI models)",
            Self::HeuristicCharsDiv4 => "Approx. chars/4 heuristic (fast estimate, not exact)",
        }
    }

    pub fn is_exact_for_family(self) -> bool {
        !matches!(self, Self::HeuristicCharsDiv4)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TruncationMode {
    None,
    PerFileLines,
    PerFileBytes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportConfig {
    pub format: ExportFormat,
    pub content_mode: ContentMode,
    pub ordering: OrderingStrategy,
    pub relevance_query: String,
    pub task_instruction: String,
    pub include_metadata_header: bool,
    pub include_file_stats: bool,
    pub include_git_diff: bool,
    pub redact_secrets: bool,
    pub tokenizer: TokenizerMode,
    pub budget_tokens: usize,
    pub truncation_mode: TruncationMode,
    pub max_lines_per_file: usize,
    pub max_bytes_per_file: usize,
    pub max_preview_bytes: usize,
    /// Explicitly overridden blocked files for THIS session and root only.
    pub session_override_paths: Vec<String>,
    /// Optional explicit Git diff text computed safely inside Rust core.
    #[serde(default)]
    pub git_diff_text: Option<String>,
}

impl Default for ExportConfig {
    fn default() -> Self {
        Self {
            format: ExportFormat::Markdown,
            content_mode: ContentMode::TreeAndContents,
            ordering: OrderingStrategy::Path,
            relevance_query: String::new(),
            task_instruction: String::new(),
            include_metadata_header: true,
            include_file_stats: true,
            include_git_diff: false,
            redact_secrets: true,
            tokenizer: TokenizerMode::HeuristicCharsDiv4,
            budget_tokens: 32_000,
            truncation_mode: TruncationMode::None,
            max_lines_per_file: 400,
            max_bytes_per_file: 32 * 1024,
            max_preview_bytes: 512 * 1024,
            session_override_paths: Vec::new(),
            git_diff_text: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedactionFinding {
    pub category: String,
    pub placeholder: String,
    pub rel_path: String,
    pub line: usize,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelevanceExplanation {
    pub rel_path: String,
    pub score: f64,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TruncationNotice {
    pub rel_path: String,
    pub original_bytes: usize,
    pub included_bytes: usize,
    pub omitted_range: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetBreakdown {
    pub file_content_bytes: usize,
    pub overhead_bytes: usize,
    pub total_bytes: usize,
    pub total_chars: usize,
    pub estimated_tokens: usize,
    pub content_tokens: usize,
    pub overhead_tokens: usize,
    pub budget_tokens: usize,
    pub over_budget: bool,
    pub utilization_pct: f64,
    pub tokenizer_mode: TokenizerMode,
    pub tokenizer_label: String,
    pub is_approximate: bool,
    pub selected_file_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetRecommendation {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub description: String,
    pub potential_token_reduction: usize,
    pub target_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaselineComparison {
    pub all_eligible_file_count: usize,
    pub all_eligible_bytes: u64,
    pub all_eligible_approx_tokens: usize,
    pub selected_file_count: usize,
    pub selected_bytes: usize,
    pub selected_tokens: usize,
    pub byte_difference: i64,
    pub approx_token_difference: i64,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleFileItem {
    pub rel_path: String,
    pub language: LanguageCategory,
    pub original_bytes: usize,
    pub exported_bytes: usize,
    pub line_count: usize,
    pub encoding: String,
    pub redaction_count: usize,
    pub truncated: bool,
    pub relevance_score: Option<f64>,
    pub relevance_reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaleFileChange {
    pub rel_path: String,
    pub kind: String, // "modified" | "deleted" | "unreadable"
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportArtifact {
    pub schema_version: u32,
    pub format: ExportFormat,
    pub content: String,
    pub preview_content: String,
    pub preview_truncated: bool,
    pub content_sha256: String,
    pub ordered_files: Vec<BundleFileItem>,
    pub redaction_findings: Vec<RedactionFinding>,
    pub truncations: Vec<TruncationNotice>,
    pub warnings: Vec<String>,
    pub stale_changes: Vec<StaleFileChange>,
    pub budget: BudgetBreakdown,
    pub recommendations: Vec<BudgetRecommendation>,
    pub comparison: Option<BaselineComparison>,
    pub relevance_explanations: Vec<RelevanceExplanation>,
    pub redaction_disclaimer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitBundlePlanPart {
    pub part_number: usize,
    pub total_parts: usize,
    pub file_paths: Vec<String>,
    pub estimated_tokens: usize,
    pub total_bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitBundlePlan {
    pub budget_tokens: usize,
    pub total_parts: usize,
    pub parts: Vec<SplitBundlePlanPart>,
    pub oversized_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub schema_version: u32,
    pub theme: String, // "dark" | "light"
    pub default_budget_tokens: usize,
    pub default_format: ExportFormat,
    pub default_tokenizer: TokenizerMode,
    pub default_max_file_size_bytes: u64,
    pub default_redact_secrets: bool,
    pub respect_gitignore: bool,
    pub exclude_default_dirs: bool,
    pub exclude_secret_paths: bool,
    pub custom_exclude_globs: Vec<String>,
    pub recent_folders: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            theme: "dark".to_string(),
            default_budget_tokens: 32_000,
            default_format: ExportFormat::Markdown,
            default_tokenizer: TokenizerMode::HeuristicCharsDiv4,
            default_max_file_size_bytes: 2 * 1024 * 1024,
            default_redact_secrets: true,
            respect_gitignore: true,
            exclude_default_dirs: true,
            exclude_secret_paths: true,
            custom_exclude_globs: Vec::new(),
            recent_folders: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentSearchMatch {
    pub rel_path: String,
    pub line_number: usize,
    pub preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentSearchResult {
    pub query: String,
    pub matches: Vec<ContentSearchMatch>,
    pub files_searched: usize,
    pub truncated: bool,
    pub warning: Option<String>,
}
