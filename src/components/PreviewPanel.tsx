import { useMemo, useState } from 'react';
import {
  AlertTriangle,
  Eye,
  FileText,
  GitCompare,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  X,
} from 'lucide-react';
import type { ExportArtifact, FileEntry, ScanReport } from '../types';
import { formatBytes, formatNumber, languageLabel, shortSha } from '../utils/format';
import { renderHighlightedLine } from '../utils/highlight';

export type PreviewTab = 'preview' | 'files' | 'exclusions' | 'diff' | 'warnings';

interface PreviewPanelProps {
  activeTab: PreviewTab;
  onTabChange: (tab: PreviewTab) => void;
  scan: ScanReport;
  artifact: ExportArtifact | null;
  previewLoading: boolean;
  previewError: string | null;
  gitDiffText: string | null;
  gitDiffTarget: string | null;
  gitDiffLoading: boolean;
  sessionOverridePaths: Set<string>;
  onRefresh: () => void;
  onDeselectFile: (relPath: string) => void;
  onOverrideExcluded: (entry: FileEntry) => void;
  onLoadRepoDiff: () => void;
}

const MAX_HIGHLIGHT_LINES = 2500;

export function PreviewPanel({
  activeTab,
  onTabChange,
  scan,
  artifact,
  previewLoading,
  previewError,
  gitDiffText,
  gitDiffTarget,
  gitDiffLoading,
  sessionOverridePaths,
  onRefresh,
  onDeselectFile,
  onOverrideExcluded,
  onLoadRepoDiff,
}: PreviewPanelProps) {
  const [exFilter, setExFilter] = useState('all');

  const warningCount =
    (artifact?.warnings.length ?? 0) + (artifact?.staleChanges.length ?? 0) + scan.warnings.length;

  const previewLines = useMemo(() => {
    if (!artifact?.previewContent) return [];
    return artifact.previewContent.split('\n');
  }, [artifact?.previewContent]);

  const exclusionCategories = useMemo(() => {
    return Object.entries(scan.stats.exclusionBreakdown).sort((a, b) => b[1] - a[1]);
  }, [scan.stats.exclusionBreakdown]);

  const filteredExcluded = useMemo(() => {
    if (exFilter === 'all') return scan.excluded;
    return scan.excluded.filter((e) => e.exclusion?.category === exFilter);
  }, [scan.excluded, exFilter]);

  return (
    <section className="panel panel-center" aria-label="Export preview and inspection">
      <div className="tabbar" role="tablist" aria-label="Preview tabs">
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'preview'}
          className={`tab ${activeTab === 'preview' ? 'tab-active' : ''}`}
          onClick={() => onTabChange('preview')}
        >
          <Eye size={13} />
          Export Preview
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'files'}
          className={`tab ${activeTab === 'files' ? 'tab-active' : ''}`}
          onClick={() => onTabChange('files')}
        >
          <FileText size={13} />
          Selected Files
          <span className="tab-count">{artifact?.orderedFiles.length ?? 0}</span>
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'exclusions'}
          className={`tab ${activeTab === 'exclusions' ? 'tab-active' : ''}`}
          onClick={() => onTabChange('exclusions')}
        >
          <ShieldCheck size={13} />
          Exclusions
          <span className="tab-count">{scan.excluded.length}</span>
        </button>
        {scan.git.isGitRepo && (
          <button
            type="button"
            role="tab"
            aria-selected={activeTab === 'diff'}
            className={`tab ${activeTab === 'diff' ? 'tab-active' : ''}`}
            onClick={() => onTabChange('diff')}
          >
            <GitCompare size={13} />
            Git Diff
            {scan.git.changedCount > 0 && (
              <span className="tab-count tab-count-warn">{scan.git.changedCount}</span>
            )}
          </button>
        )}
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'warnings'}
          className={`tab ${activeTab === 'warnings' ? 'tab-active' : ''}`}
          onClick={() => onTabChange('warnings')}
        >
          <AlertTriangle size={13} />
          Warnings
          {warningCount > 0 && (
            <span
              className={`tab-count ${
                (artifact?.staleChanges.length ?? 0) > 0 ? 'tab-count-danger' : 'tab-count-warn'
              }`}
            >
              {warningCount}
            </span>
          )}
        </button>
      </div>

      {artifact && artifact.staleChanges.length > 0 && (
        <div className="banner banner-danger" role="alert">
          <span>
            <strong>Workspace changed since scan:</strong> {artifact.staleChanges.length} selected
            file(s) were modified or deleted. Refresh before exporting to keep preview and output in
            sync.
          </span>
          <button type="button" className="btn btn-sm" onClick={onRefresh}>
            <RefreshCw size={12} />
            Refresh
          </button>
        </div>
      )}

      {previewError && (
        <div className="banner banner-danger" role="alert">
          <span>{previewError}</span>
        </div>
      )}

      {activeTab === 'preview' && (
        <>
          <div className="preview-meta-bar">
            <span>
              {artifact ? (
                <>
                  {artifact.format.toUpperCase()} · {artifact.orderedFiles.length} file(s) ·{' '}
                  {formatBytes(artifact.budget.totalBytes)} ·{' '}
                  {formatNumber(artifact.budget.totalChars)} chars · SHA-256{' '}
                  {shortSha(artifact.contentSha256)}
                </>
              ) : (
                'No preview generated yet'
              )}
            </span>
            <span>
              {previewLoading
                ? 'Updating exact preview…'
                : artifact && artifact.redactionFindings.length > 0
                  ? `${artifact.redactionFindings.reduce((acc, f) => acc + f.count, 0)} redaction(s) applied`
                  : 'Exact export bytes (live)'}
            </span>
          </div>

          {artifact?.previewTruncated && (
            <div className="banner banner-warn">
              <span>
                Preview display capped at {formatBytes(artifact.previewContent.length)} for UI
                responsiveness. Copy &amp; Save still export the complete{' '}
                {formatBytes(artifact.budget.totalBytes)} bundle.
              </span>
            </div>
          )}

          {!artifact || artifact.orderedFiles.length === 0 ? (
            <div className="empty-state">
              <Eye size={26} style={{ opacity: 0.45 }} />
              <strong>No files selected</strong>
              <span style={{ fontSize: 12 }}>
                Select files or folders in the left panel to generate an exact export preview.
              </span>
            </div>
          ) : previewLines.length <= MAX_HIGHLIGHT_LINES ? (
            <pre className="code-view" aria-label="Export preview content">
              {previewLines.map((line, i) => (
                <div key={i}>{renderHighlightedLine(line, artifact.format) || '\n'}</div>
              ))}
            </pre>
          ) : (
            <pre className="code-view" aria-label="Export preview content">
              {artifact.previewContent}
            </pre>
          )}
        </>
      )}

      {activeTab === 'files' && (
        <div className="list-scroll">
          {!artifact || artifact.orderedFiles.length === 0 ? (
            <div className="empty-state">
              <span>
                Select files to inspect their export order, bytes, redactions, and scores.
              </span>
            </div>
          ) : (
            artifact.orderedFiles.map((item, idx) => (
              <div key={item.relPath} className="card">
                <div className="card-row">
                  <span
                    className="mono"
                    style={{ fontSize: 12, fontWeight: 500, wordBreak: 'break-all' }}
                  >
                    {idx + 1}. {item.relPath}
                  </span>
                  <button
                    type="button"
                    className="btn btn-sm btn-ghost"
                    onClick={() => onDeselectFile(item.relPath)}
                    aria-label={`Remove ${item.relPath}`}
                  >
                    <X size={13} />
                  </button>
                </div>
                <div
                  style={{
                    display: 'flex',
                    flexWrap: 'wrap',
                    gap: 8,
                    fontSize: 11.5,
                    color: 'var(--text-secondary)',
                  }}
                >
                  <span>{languageLabel(item.language)}</span>
                  <span className="mono">{formatBytes(item.exportedBytes)}</span>
                  <span>{item.lineCount} lines</span>
                  <span>{item.encoding}</span>
                  {item.redactionCount > 0 && (
                    <span className="pill-mini pill-secret">{item.redactionCount} redacted</span>
                  )}
                  {item.truncated && <span className="pill-mini pill-git">truncated</span>}
                  {item.relevanceScore !== null && item.relevanceScore > 0 && (
                    <span className="mono" style={{ color: 'var(--accent)' }}>
                      score {item.relevanceScore.toFixed(1)}
                    </span>
                  )}
                </div>
                {item.relevanceReasons.length > 0 &&
                  item.relevanceScore !== null &&
                  item.relevanceScore > 0 && (
                    <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>
                      {item.relevanceReasons.join(' · ')}
                    </div>
                  )}
              </div>
            ))
          )}
        </div>
      )}

      {activeTab === 'exclusions' && (
        <div className="list-scroll">
          <div className="preset-row">
            <button
              type="button"
              className={`chip ${exFilter === 'all' ? 'chip-active' : ''}`}
              onClick={() => setExFilter('all')}
            >
              All ({scan.excluded.length})
            </button>
            {exclusionCategories.map(([cat, count]) => (
              <button
                key={cat}
                type="button"
                className={`chip ${exFilter === cat ? 'chip-active' : ''}`}
                onClick={() => setExFilter(cat)}
              >
                {cat.replace(/_/g, ' ')} ({count})
              </button>
            ))}
          </div>

          {filteredExcluded.length === 0 ? (
            <div className="empty-state">
              <span>No excluded entries in this category.</span>
            </div>
          ) : (
            filteredExcluded.slice(0, 500).map((entry) => {
              const overridden = sessionOverridePaths.has(entry.relPath);
              return (
                <div key={entry.relPath} className="card">
                  <div className="card-row">
                    <span className="mono" style={{ fontSize: 12, wordBreak: 'break-all' }}>
                      {entry.isSecretPath && (
                        <ShieldAlert
                          size={12}
                          style={{
                            color: 'var(--danger)',
                            marginRight: 5,
                            verticalAlign: 'middle',
                          }}
                        />
                      )}
                      {entry.relPath}
                    </span>
                    {entry.exclusion?.overridable && !entry.isDir && (
                      <button
                        type="button"
                        className={`btn btn-sm ${overridden ? 'btn-danger' : ''}`}
                        onClick={() => onOverrideExcluded(entry)}
                      >
                        {overridden ? 'Remove override' : 'Include for session'}
                      </button>
                    )}
                  </div>
                  <div style={{ fontSize: 11.5, color: 'var(--text-secondary)' }}>
                    {entry.exclusion?.reason}
                    {entry.exclusion?.ruleSource && (
                      <span className="mono" style={{ color: 'var(--text-muted)' }}>
                        {' '}
                        · {entry.exclusion.ruleSource}
                      </span>
                    )}
                  </div>
                </div>
              );
            })
          )}
          {filteredExcluded.length > 500 && (
            <div style={{ fontSize: 11.5, color: 'var(--text-muted)', textAlign: 'center' }}>
              Showing first 500 of {filteredExcluded.length} excluded entries.
            </div>
          )}
        </div>
      )}

      {activeTab === 'diff' && (
        <>
          <div className="preview-meta-bar">
            <span>
              Read-only Git diff · {gitDiffTarget ? gitDiffTarget : 'entire working tree vs HEAD'}
            </span>
            <button
              type="button"
              className="btn btn-sm"
              onClick={onLoadRepoDiff}
              disabled={gitDiffLoading}
            >
              {gitDiffLoading ? 'Loading…' : 'Show Full Diff'}
            </button>
          </div>
          {!gitDiffText ? (
            <div className="empty-state">
              <GitCompare size={24} style={{ opacity: 0.45 }} />
              <span>
                {gitDiffLoading
                  ? 'Reading safe read-only diff…'
                  : 'No unstaged/staged diff against HEAD, or click "Show Full Diff".'}
              </span>
            </div>
          ) : (
            <pre className="code-view">
              {gitDiffText.split('\n').map((line, i) => (
                <div
                  key={i}
                  style={{
                    color: line.startsWith('+')
                      ? 'var(--ok)'
                      : line.startsWith('-')
                        ? 'var(--danger)'
                        : line.startsWith('@@')
                          ? 'var(--accent)'
                          : undefined,
                  }}
                >
                  {line || '\n'}
                </div>
              ))}
            </pre>
          )}
        </>
      )}

      {activeTab === 'warnings' && (
        <div className="list-scroll">
          {artifact && artifact.redactionFindings.length > 0 && (
            <div className="card">
              <strong style={{ fontSize: 12.5 }}>
                Redaction Summary ({artifact.redactionFindings.reduce((a, b) => a + b.count, 0)}{' '}
                replacements — original values never stored or displayed)
              </strong>
              {artifact.redactionFindings.map((f, i) => (
                <div key={i} className="card-row" style={{ fontSize: 11.5 }}>
                  <span className="mono">
                    {f.relPath}:{f.line}
                  </span>
                  <span className="pill-mini pill-secret">
                    {f.category} ×{f.count}
                  </span>
                </div>
              ))}
            </div>
          )}

          {artifact && artifact.staleChanges.length > 0 && (
            <div className="card" style={{ borderColor: 'rgba(224,92,77,0.45)' }}>
              <strong style={{ color: 'var(--danger)', fontSize: 12.5 }}>
                Snapshot Changes ({artifact.staleChanges.length})
              </strong>
              {artifact.staleChanges.map((c, i) => (
                <div key={i} style={{ fontSize: 11.5 }}>
                  <span className="mono">{c.relPath}</span> — {c.kind}: {c.detail}
                </div>
              ))}
            </div>
          )}

          {artifact &&
            artifact.warnings.map((w, i) => (
              <div key={`aw-${i}`} className="card" style={{ fontSize: 12 }}>
                {w}
              </div>
            ))}

          {scan.warnings.map((w, i) => (
            <div key={`sw-${i}`} className="card" style={{ fontSize: 12 }}>
              <strong>{w.code}</strong>
              {w.relPath ? ` (${w.relPath})` : ''}: {w.message}
            </div>
          ))}

          {warningCount === 0 && (!artifact || artifact.redactionFindings.length === 0) && (
            <div className="empty-state">
              <ShieldCheck size={24} style={{ color: 'var(--ok)', opacity: 0.7 }} />
              <span>No warnings or redaction findings for the current selection.</span>
            </div>
          )}
        </div>
      )}
    </section>
  );
}
