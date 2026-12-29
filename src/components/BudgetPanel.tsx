import { AlertTriangle, Scissors, ShieldCheck } from 'lucide-react';
import type {
  ContentMode,
  ExportArtifact,
  ExportConfig,
  ExportFormat,
  OrderingStrategy,
  SplitBundlePlan,
  TokenizerMode,
  TruncationMode,
} from '../types';
import { formatBytes, formatNumber, formatTokensCompact } from '../utils/format';

interface BudgetPanelProps {
  width: number;
  config: ExportConfig;
  artifact: ExportArtifact | null;
  splitPlan: SplitBundlePlan | null;
  isGitRepo: boolean;
  onConfigChange: (patch: Partial<ExportConfig>) => void;
  onExcludePaths: (paths: string[]) => void;
  onRequestSplitPreview: () => void;
}

const BUDGET_PRESETS = [8_000, 16_000, 32_000, 64_000, 128_000];

export function BudgetPanel({
  width,
  config,
  artifact,
  splitPlan,
  isGitRepo,
  onConfigChange,
  onExcludePaths,
  onRequestSplitPreview,
}: BudgetPanelProps) {
  const budget = artifact?.budget;
  const pct = budget ? Math.min(100, budget.utilizationPct) : 0;
  const fillClass = budget?.overBudget
    ? 'meter-fill meter-fill-over'
    : (budget?.utilizationPct ?? 0) >= 85
      ? 'meter-fill meter-fill-warn'
      : 'meter-fill';

  return (
    <aside
      className="panel"
      style={{ width, flexShrink: 0 }}
      aria-label="Budget and export settings"
    >
      <div className="panel-header">
        <span className="panel-title">Budget &amp; Export</span>
      </div>

      <div className="right-scroll">
        {/* Budget Meter */}
        <section className="section" aria-label="Context budget meter">
          <div className="meter-box">
            <div className="meter-big">
              <span
                className="meter-value"
                style={{ color: budget?.overBudget ? 'var(--danger)' : 'var(--text-primary)' }}
              >
                {budget ? formatTokensCompact(budget.estimatedTokens) : '0'}
              </span>
              <span style={{ fontSize: 11.5, color: 'var(--text-secondary)' }} className="mono">
                / {formatTokensCompact(config.budgetTokens)} tok
              </span>
            </div>

            <div
              className="meter-track"
              role="progressbar"
              aria-valuenow={Math.round(budget?.utilizationPct ?? 0)}
              aria-valuemin={0}
              aria-valuemax={100}
              aria-label="Context budget utilization"
            >
              <div className={fillClass} style={{ width: `${pct}%` }} />
            </div>

            <div
              style={{
                fontSize: 11,
                color: budget?.overBudget ? 'var(--danger)' : 'var(--text-muted)',
              }}
            >
              {budget?.overBudget
                ? `Over budget by ${formatNumber(budget.estimatedTokens - budget.budgetTokens)} est. tokens (${budget.utilizationPct}%)`
                : `${budget?.utilizationPct ?? 0}% used · ${budget?.isApproximate ? 'approx. estimate' : 'exact for tokenizer family'}`}
            </div>

            <div className="kv-grid">
              <span>Selected files</span>
              <strong>{budget?.selectedFileCount ?? 0}</strong>
              <span>File content bytes</span>
              <strong>{formatBytes(budget?.fileContentBytes ?? 0)}</strong>
              <span>Format/tree overhead</span>
              <strong>{formatBytes(budget?.overheadBytes ?? 0)}</strong>
              <span>Total export bytes</span>
              <strong>{formatBytes(budget?.totalBytes ?? 0)}</strong>
              <span>Total characters</span>
              <strong>{formatNumber(budget?.totalChars ?? 0)}</strong>
            </div>
          </div>

          <div className="preset-row" role="group" aria-label="Budget presets">
            {BUDGET_PRESETS.map((presetVal) => (
              <button
                key={presetVal}
                type="button"
                className={`chip ${config.budgetTokens === presetVal ? 'chip-active' : ''}`}
                onClick={() => onConfigChange({ budgetTokens: presetVal })}
              >
                {presetVal / 1000}k
              </button>
            ))}
          </div>

          <div className="field">
            <label className="field-label" htmlFor="custom-budget-input">
              Custom budget (tokens)
            </label>
            <input
              id="custom-budget-input"
              type="number"
              min={512}
              max={2_000_000}
              step={500}
              className="input mono"
              value={config.budgetTokens}
              onChange={(e) => {
                const v = Math.max(512, Number(e.target.value) || 8000);
                onConfigChange({ budgetTokens: v });
              }}
            />
          </div>

          <div className="field">
            <label className="field-label" htmlFor="tokenizer-select">
              Token estimator (offline)
            </label>
            <select
              id="tokenizer-select"
              className="select"
              value={config.tokenizer}
              onChange={(e) => onConfigChange({ tokenizer: e.target.value as TokenizerMode })}
            >
              <option value="heuristic_chars_div4">Fast heuristic (chars / 4, approx.)</option>
              <option value="cl100k_base">cl100k_base (offline BPE)</option>
              <option value="o200k_base">o200k_base (offline BPE)</option>
            </select>
            <span style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>
              {budget?.tokenizerLabel ?? 'Offline estimation; actual provider counts may differ.'}
            </span>
          </div>
        </section>

        {/* Over-budget recommendations */}
        {artifact && artifact.recommendations.length > 0 && (
          <section className="section">
            <div className="section-label">
              <span>Budget Recommendations</span>
              <AlertTriangle size={12} style={{ color: 'var(--accent)' }} />
            </div>
            {artifact.recommendations.map((rec) => (
              <div key={rec.id} className="rec-box">
                <div className="rec-title">{rec.title}</div>
                <div className="rec-desc">{rec.description}</div>
                {rec.kind === 'exclude_paths' && rec.targetPaths.length > 0 && (
                  <button
                    type="button"
                    className="btn btn-sm"
                    style={{ alignSelf: 'flex-start', marginTop: 2 }}
                    onClick={() => onExcludePaths(rec.targetPaths)}
                  >
                    Apply exclusion
                  </button>
                )}
                {rec.kind === 'split_bundles' && (
                  <button
                    type="button"
                    className="btn btn-sm"
                    style={{ alignSelf: 'flex-start', marginTop: 2 }}
                    onClick={onRequestSplitPreview}
                  >
                    <Scissors size={11} />
                    Preview split plan
                  </button>
                )}
              </div>
            ))}
          </section>
        )}

        {splitPlan && splitPlan.totalParts > 0 && (
          <section className="section">
            <div className="section-label">Split Plan ({splitPlan.totalParts} parts)</div>
            {splitPlan.parts.map((p) => (
              <div key={p.partNumber} className="rec-box" style={{ fontSize: 11 }}>
                <div className="card-row">
                  <strong>
                    Part {p.partNumber}/{p.totalParts}
                  </strong>
                  <span className="mono">
                    {p.filePaths.length} files · ~{formatTokensCompact(p.estimatedTokens)} tok
                  </span>
                </div>
              </div>
            ))}
            {splitPlan.oversizedFiles.length > 0 && (
              <div style={{ fontSize: 11, color: 'var(--warn)' }}>
                Oversized single file(s): {splitPlan.oversizedFiles.join(', ')}
              </div>
            )}
          </section>
        )}

        {/* Export format & options */}
        <section className="section">
          <div className="section-label">Export Format</div>
          <div className="seg-group" role="group" aria-label="Export format">
            {(
              [
                ['markdown', 'MD'],
                ['xml', 'XML'],
                ['json', 'JSON'],
                ['plain_text', 'TXT'],
              ] as [ExportFormat, string][]
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                className={`seg-btn ${config.format === id ? 'seg-btn-active' : ''}`}
                aria-pressed={config.format === id}
                onClick={() => onConfigChange({ format: id })}
              >
                {label}
              </button>
            ))}
          </div>

          <div className="field">
            <label className="field-label" htmlFor="content-mode-select">
              Bundle contents
            </label>
            <select
              id="content-mode-select"
              className="select"
              value={config.contentMode}
              onChange={(e) => onConfigChange({ contentMode: e.target.value as ContentMode })}
            >
              <option value="tree_and_contents">Tree + File Contents</option>
              <option value="contents_only">File Contents Only</option>
              <option value="tree_only">File Tree Only</option>
            </select>
          </div>

          <div className="field">
            <label className="field-label" htmlFor="ordering-select">
              Ordering strategy
            </label>
            <select
              id="ordering-select"
              className="select"
              value={config.ordering}
              onChange={(e) => onConfigChange({ ordering: e.target.value as OrderingStrategy })}
            >
              <option value="path">Alphabetical by path</option>
              <option value="language">Grouped by language</option>
              <option value="size_asc">Smallest files first</option>
              <option value="size_desc">Largest files first</option>
              <option value="relevance">Heuristic relevance</option>
            </select>
          </div>

          {config.ordering === 'relevance' && (
            <div className="field">
              <label className="field-label" htmlFor="relevance-query">
                Relevance topic (offline keyword heuristic)
              </label>
              <input
                id="relevance-query"
                type="text"
                className="input"
                placeholder="e.g. parser index search"
                value={config.relevanceQuery}
                onChange={(e) => onConfigChange({ relevanceQuery: e.target.value })}
              />
              <span style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>
                Scores filename, path, content matches, entry points, and Git changes (no AI model).
              </span>
            </div>
          )}

          <div className="field">
            <label className="field-label" htmlFor="task-instruction">
              Task instruction (kept separate from repo data)
            </label>
            <textarea
              id="task-instruction"
              className="textarea"
              placeholder="Optional: explain what you want the assistant to do…"
              value={config.taskInstruction}
              onChange={(e) => onConfigChange({ taskInstruction: e.target.value })}
            />
          </div>
        </section>

        {/* Truncation */}
        <section className="section">
          <div className="section-label">Explicit Truncation</div>
          <select
            className="select"
            aria-label="Truncation mode"
            value={config.truncationMode}
            onChange={(e) => onConfigChange({ truncationMode: e.target.value as TruncationMode })}
          >
            <option value="none">No truncation (preserve full files)</option>
            <option value="per_file_lines">Cap lines per file (marked)</option>
            <option value="per_file_bytes">Cap bytes per file (marked)</option>
          </select>
          {config.truncationMode === 'per_file_lines' && (
            <input
              type="number"
              min={10}
              max={10000}
              className="input mono"
              aria-label="Max lines per file"
              value={config.maxLinesPerFile}
              onChange={(e) =>
                onConfigChange({ maxLinesPerFile: Math.max(10, Number(e.target.value) || 400) })
              }
            />
          )}
          {config.truncationMode === 'per_file_bytes' && (
            <input
              type="number"
              min={256}
              max={524288}
              className="input mono"
              aria-label="Max bytes per file"
              value={config.maxBytesPerFile}
              onChange={(e) =>
                onConfigChange({ maxBytesPerFile: Math.max(256, Number(e.target.value) || 32768) })
              }
            />
          )}
        </section>

        {/* Safety & Metadata toggles */}
        <section className="section">
          <div className="section-label">
            <span>Safety &amp; Metadata</span>
            <ShieldCheck size={12} style={{ color: 'var(--ok)' }} />
          </div>
          <label className="toggle-row">
            <span>Redact detected secrets</span>
            <input
              type="checkbox"
              checked={config.redactSecrets}
              onChange={(e) => onConfigChange({ redactSecrets: e.target.checked })}
            />
          </label>
          <label className="toggle-row">
            <span>Include metadata header</span>
            <input
              type="checkbox"
              checked={config.includeMetadataHeader}
              onChange={(e) => onConfigChange({ includeMetadataHeader: e.target.checked })}
            />
          </label>
          <label className="toggle-row">
            <span>Include per-file stats</span>
            <input
              type="checkbox"
              checked={config.includeFileStats}
              onChange={(e) => onConfigChange({ includeFileStats: e.target.checked })}
            />
          </label>
          {isGitRepo && (
            <label className="toggle-row">
              <span>Append read-only Git diff</span>
              <input
                type="checkbox"
                checked={config.includeGitDiff}
                onChange={(e) => onConfigChange({ includeGitDiff: e.target.checked })}
              />
            </label>
          )}
          <div className="disclaimer-note">
            Automated secret detection is best-effort and may miss sensitive values. Review output
            before sending it to any AI provider.
          </div>
        </section>

        {/* Baseline comparison */}
        {artifact?.comparison && (
          <section className="section">
            <div className="section-label">vs. All Eligible Text</div>
            <div className="kv-grid">
              <span>All eligible</span>
              <strong>
                {artifact.comparison.allEligibleFileCount} files ·{' '}
                {formatBytes(artifact.comparison.allEligibleBytes)}
              </strong>
              <span>Selected export</span>
              <strong>
                {artifact.comparison.selectedFileCount} files ·{' '}
                {formatBytes(artifact.comparison.selectedBytes)}
              </strong>
              <span>Byte diff</span>
              <strong>{formatBytes(artifact.comparison.byteDifference)}</strong>
              <span>Est. token diff</span>
              <strong>{formatNumber(artifact.comparison.approxTokenDifference)}</strong>
            </div>
          </section>
        )}
      </div>
    </aside>
  );
}
