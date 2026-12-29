export type LanguageCategory =
  | 'rust'
  | 'type_script'
  | 'java_script'
  | 'python'
  | 'dart'
  | 'go'
  | 'c'
  | 'cpp'
  | 'c_sharp'
  | 'java'
  | 'kotlin'
  | 'swift'
  | 'ruby'
  | 'php'
  | 'sql'
  | 'shell'
  | 'html'
  | 'css'
  | 'json'
  | 'yaml'
  | 'toml'
  | 'xml'
  | 'markdown'
  | 'other_text';

export type ExclusionCategory =
  | 'git_metadata'
  | 'default_dir'
  | 'gitignore'
  | 'custom_glob'
  | 'secret_path'
  | 'binary'
  | 'unsupported_encoding'
  | 'size_limit'
  | 'symlink_or_reparse'
  | 'unreadable'
  | 'archive_or_media'
  | 'minified_bundle';

export interface ExclusionInfo {
  category: ExclusionCategory;
  reason: string;
  ruleSource: string | null;
  overridable: boolean;
}

export type FileRole = 'source' | 'test' | 'doc' | 'config' | 'other';

export type GitFileStatus =
  'modified' | 'added' | 'deleted' | 'renamed' | 'untracked' | 'staged' | 'staged_and_modified';

export interface FileSnapshot {
  sizeBytes: number;
  modifiedUnixMs: number | null;
  contentSha256: string | null;
}

export interface FileEntry {
  relPath: string;
  name: string;
  extension: string | null;
  language: LanguageCategory;
  role: FileRole;
  sizeBytes: number;
  modifiedUnixMs: number | null;
  encoding: string | null;
  lineCount: number | null;
  isDir: boolean;
  isEligible: boolean;
  isSecretPath: boolean;
  secretFindingCount: number;
  exclusion: ExclusionInfo | null;
  gitStatus: GitFileStatus | null;
  snapshot: FileSnapshot;
  approxTokens: number;
}

export interface ScanWarning {
  relPath: string | null;
  code: string;
  message: string;
}

export interface ScanProgress {
  scannedEntries: number;
  eligibleFiles: number;
  excludedEntries: number;
  currentPath: string;
  done: boolean;
}

export interface ScanOptions {
  maxFileSizeBytes: number;
  maxTotalEntries: number;
  respectGitignore: boolean;
  excludeDefaultDirs: boolean;
  excludeSecretPaths: boolean;
  customExcludeGlobs: string[];
  includeHidden: boolean;
  followSymlinks: boolean;
}

export interface ScanStats {
  totalEntriesSeen: number;
  eligibleFileCount: number;
  excludedCount: number;
  eligibleTotalBytes: number;
  durationMs: number;
  filesPerSec: number;
  exclusionBreakdown: Record<string, number>;
  languageBreakdown: Record<string, number>;
  truncatedByEntryLimit: boolean;
}

export interface GitSummary {
  isGitRepo: boolean;
  branch: string | null;
  headShort: string | null;
  changedCount: number;
  stagedCount: number;
  unstagedCount: number;
  untrackedCount: number;
  warning: string | null;
}

export interface ScanReport {
  rootName: string;
  rootPath: string;
  scannedAtIso: string;
  files: FileEntry[];
  excluded: FileEntry[];
  warnings: ScanWarning[];
  stats: ScanStats;
  git: GitSummary;
  snapshotId: string;
}

export type ExportFormat = 'markdown' | 'xml' | 'json' | 'plain_text';
export type ContentMode = 'tree_and_contents' | 'contents_only' | 'tree_only';
export type OrderingStrategy = 'path' | 'language' | 'size_asc' | 'size_desc' | 'relevance';
export type TokenizerMode = 'cl100k_base' | 'o200k_base' | 'heuristic_chars_div4';
export type TruncationMode = 'none' | 'per_file_lines' | 'per_file_bytes';

export interface ExportConfig {
  format: ExportFormat;
  contentMode: ContentMode;
  ordering: OrderingStrategy;
  relevanceQuery: string;
  taskInstruction: string;
  includeMetadataHeader: boolean;
  includeFileStats: boolean;
  includeGitDiff: boolean;
  redactSecrets: boolean;
  tokenizer: TokenizerMode;
  budgetTokens: number;
  truncationMode: TruncationMode;
  maxLinesPerFile: number;
  maxBytesPerFile: number;
  maxPreviewBytes: number;
  sessionOverridePaths: string[];
  gitDiffText?: string | null;
}

export interface RedactionFinding {
  category: string;
  placeholder: string;
  relPath: string;
  line: number;
  count: number;
}

export interface RelevanceExplanation {
  relPath: string;
  score: number;
  reasons: string[];
}

export interface TruncationNotice {
  relPath: string;
  originalBytes: number;
  includedBytes: number;
  omittedRange: string;
}

export interface BudgetBreakdown {
  fileContentBytes: number;
  overheadBytes: number;
  totalBytes: number;
  totalChars: number;
  estimatedTokens: number;
  contentTokens: number;
  overheadTokens: number;
  budgetTokens: number;
  overBudget: boolean;
  utilizationPct: number;
  tokenizerMode: TokenizerMode;
  tokenizerLabel: string;
  isApproximate: boolean;
  selectedFileCount: number;
}

export interface BudgetRecommendation {
  id: string;
  kind: string;
  title: string;
  description: string;
  potentialTokenReduction: number;
  targetPaths: string[];
}

export interface BaselineComparison {
  allEligibleFileCount: number;
  allEligibleBytes: number;
  allEligibleApproxTokens: number;
  selectedFileCount: number;
  selectedBytes: number;
  selectedTokens: number;
  byteDifference: number;
  approxTokenDifference: number;
  note: string;
}

export interface BundleFileItem {
  relPath: string;
  language: LanguageCategory;
  originalBytes: number;
  exportedBytes: number;
  lineCount: number;
  encoding: string;
  redactionCount: number;
  truncated: boolean;
  relevanceScore: number | null;
  relevanceReasons: string[];
}

export interface StaleFileChange {
  relPath: string;
  kind: string;
  detail: string;
}

export interface ExportArtifact {
  schemaVersion: number;
  format: ExportFormat;
  content: string;
  previewContent: string;
  previewTruncated: boolean;
  contentSha256: string;
  orderedFiles: BundleFileItem[];
  redactionFindings: RedactionFinding[];
  truncations: TruncationNotice[];
  warnings: string[];
  staleChanges: StaleFileChange[];
  budget: BudgetBreakdown;
  recommendations: BudgetRecommendation[];
  comparison: BaselineComparison | null;
  relevanceExplanations: RelevanceExplanation[];
  redactionDisclaimer: string;
}

export interface SplitBundlePlanPart {
  partNumber: number;
  totalParts: number;
  filePaths: string[];
  estimatedTokens: number;
  totalBytes: number;
}

export interface SplitBundlePlan {
  budgetTokens: number;
  totalParts: number;
  parts: SplitBundlePlanPart[];
  oversizedFiles: string[];
}

export interface AppSettings {
  schemaVersion: number;
  theme: 'dark' | 'light';
  defaultBudgetTokens: number;
  defaultFormat: ExportFormat;
  defaultTokenizer: TokenizerMode;
  defaultMaxFileSizeBytes: number;
  defaultRedactSecrets: boolean;
  respectGitignore: boolean;
  excludeDefaultDirs: boolean;
  excludeSecretPaths: boolean;
  customExcludeGlobs: string[];
  recentFolders: string[];
}

export interface ContentSearchMatch {
  relPath: string;
  lineNumber: number;
  preview: string;
}

export interface ContentSearchResult {
  query: string;
  matches: ContentSearchMatch[];
  filesSearched: number;
  truncated: boolean;
  warning: string | null;
}

export interface SaveResult {
  path: string;
  bytesWritten: number;
  sha256: string;
  staleDetected: boolean;
}

export interface SplitExportResult {
  files: string[];
  totalFiles: number;
}

export type PresetFilter = 'all' | 'source' | 'tests' | 'docs' | 'config' | 'changed' | 'custom';
