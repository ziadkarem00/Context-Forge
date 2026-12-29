import { useEffect, useMemo, useRef, useState } from 'react';
import {
  ChevronDown,
  ChevronRight,
  FileCode2,
  Folder,
  FolderOpen,
  Search,
  ShieldAlert,
  X,
} from 'lucide-react';
import type { ContentSearchResult, FileEntry, PresetFilter, ScanReport } from '../types';
import { buildFileTree, collectAllDirPaths, filterFiles, flattenTree } from '../utils/tree';
import { formatBytes, languageLabel } from '../utils/format';

interface FileTreePanelProps {
  width: number;
  scan: ScanReport;
  selectedPaths: Set<string>;
  sessionOverridePaths: Set<string>;
  search: string;
  preset: PresetFilter;
  languageFilter: string;
  contentSearchResult: ContentSearchResult | null;
  searchingContent: boolean;
  onSearchChange: (q: string) => void;
  onRunContentSearch: (q: string) => void;
  onClearContentSearch: () => void;
  onPresetChange: (p: PresetFilter) => void;
  onLanguageFilterChange: (l: string) => void;
  onToggleFile: (relPath: string) => void;
  onToggleDir: (eligibleDescendants: string[], shouldSelect: boolean) => void;
  onOverrideExcluded: (entry: FileEntry) => void;
  onIncludeVisible: (paths: string[]) => void;
  onExcludeAll: () => void;
  onInvertVisible: (paths: string[]) => void;
  onInspectFileDiff?: (relPath: string) => void;
}

const ROW_HEIGHT = 26;
const OVERSCAN = 12;

export function FileTreePanel({
  width,
  scan,
  selectedPaths,
  sessionOverridePaths,
  search,
  preset,
  languageFilter,
  contentSearchResult,
  searchingContent,
  onSearchChange,
  onRunContentSearch,
  onClearContentSearch,
  onPresetChange,
  onLanguageFilterChange,
  onToggleFile,
  onToggleDir,
  onOverrideExcluded,
  onIncludeVisible,
  onExcludeAll,
  onInvertVisible,
  onInspectFileDiff,
}: FileTreePanelProps) {
  const [showExcluded, setShowExcluded] = useState(false);
  const [expandedDirs, setExpandedDirs] = useState<Set<string>>(new Set());
  const [contentQuery, setContentQuery] = useState('');
  const [scrollTop, setScrollTop] = useState(0);
  const [viewportHeight, setViewportHeight] = useState(500);
  const scrollRef = useRef<HTMLDivElement | null>(null);

  const contentMatchPaths = useMemo(() => {
    if (!contentSearchResult) return null;
    return new Set(contentSearchResult.matches.map((m) => m.relPath));
  }, [contentSearchResult]);

  const filteredEligible = useMemo(
    () => filterFiles(scan.files, search, preset, languageFilter, contentMatchPaths),
    [scan.files, search, preset, languageFilter, contentMatchPaths],
  );

  const combinedEntries = useMemo(() => {
    if (!showExcluded) return filteredEligible;
    const q = search.trim().toLowerCase();
    const filteredEx = scan.excluded.filter((e) => {
      if (!q) return true;
      return (
        e.relPath.toLowerCase().includes(q) || (e.exclusion?.reason ?? '').toLowerCase().includes(q)
      );
    });
    return [...filteredEligible, ...filteredEx];
  }, [filteredEligible, scan.excluded, showExcluded, search]);

  const treeNodes = useMemo(() => buildFileTree(combinedEntries), [combinedEntries]);

  // Auto-expand top levels when a new scan loads
  useEffect(() => {
    const initial = new Set<string>();
    const roots = buildFileTree(scan.files);
    for (const n of roots) {
      if (n.isDir) {
        initial.add(n.relPath);
        for (const c of n.children) {
          if (c.isDir) initial.add(c.relPath);
        }
      }
    }
    setExpandedDirs(initial);
  }, [scan.snapshotId, scan.files]);

  const autoExpandAll = search.trim().length > 0 || preset !== 'all' || contentMatchPaths !== null;

  const flatRows = useMemo(
    () => flattenTree(treeNodes, expandedDirs, selectedPaths, autoExpandAll),
    [treeNodes, expandedDirs, selectedPaths, autoExpandAll],
  );

  useEffect(() => {
    const el = scrollRef.current;
    if (!el) return;
    const update = () => setViewportHeight(el.clientHeight || 500);
    update();
    if (typeof ResizeObserver !== 'undefined') {
      const ro = new ResizeObserver(update);
      ro.observe(el);
      return () => ro.disconnect();
    }
    return undefined;
  }, []);

  const totalHeight = flatRows.length * ROW_HEIGHT;
  const startIndex = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN);
  const endIndex = Math.min(
    flatRows.length,
    Math.ceil((scrollTop + viewportHeight) / ROW_HEIGHT) + OVERSCAN,
  );
  const visibleRows = flatRows.slice(startIndex, endIndex);

  const selectedBytes = useMemo(() => {
    let total = 0;
    for (const f of scan.files) {
      if (selectedPaths.has(f.relPath)) total += f.sizeBytes;
    }
    return total;
  }, [scan.files, selectedPaths]);

  const languageOptions = useMemo(() => {
    const counts = new Map<string, number>();
    for (const f of scan.files) {
      counts.set(f.language, (counts.get(f.language) ?? 0) + 1);
    }
    return Array.from(counts.entries()).sort((a, b) => b[1] - a[1]);
  }, [scan.files]);

  const visibleEligiblePaths = useMemo(
    () => filteredEligible.map((f) => f.relPath),
    [filteredEligible],
  );

  const toggleExpandDir = (relPath: string) => {
    setExpandedDirs((prev) => {
      const next = new Set(prev);
      if (next.has(relPath)) next.delete(relPath);
      else next.add(relPath);
      return next;
    });
  };

  const presets: { id: PresetFilter; label: string; show?: boolean }[] = [
    { id: 'all', label: 'All' },
    { id: 'source', label: 'Source' },
    { id: 'tests', label: 'Tests' },
    { id: 'docs', label: 'Docs' },
    { id: 'config', label: 'Config' },
    {
      id: 'changed',
      label: `Changed${scan.git.changedCount ? ` (${scan.git.changedCount})` : ''}`,
      show: scan.git.isGitRepo,
    },
  ];

  return (
    <aside className="panel" style={{ width, flexShrink: 0 }} aria-label="Repository files">
      <div className="panel-header">
        <span className="panel-title">Files ({scan.files.length})</span>
        <div style={{ display: 'flex', gap: 4 }}>
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={() => setExpandedDirs(collectAllDirPaths(treeNodes))}
            title="Expand all folders"
          >
            Expand
          </button>
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={() => setExpandedDirs(new Set())}
            title="Collapse all folders"
          >
            Collapse
          </button>
        </div>
      </div>

      <div className="tree-controls">
        <div className="search-wrap">
          <Search size={13} className="search-icon" />
          <input
            id="file-search-input"
            type="text"
            className="input search-input"
            placeholder="Filter by path or extension…"
            aria-label="Filter files by path or extension"
            value={search}
            onChange={(e) => onSearchChange(e.target.value)}
          />
          {search && (
            <button
              type="button"
              className="search-clear"
              onClick={() => onSearchChange('')}
              aria-label="Clear path filter"
            >
              <X size={13} />
            </button>
          )}
        </div>

        <form
          onSubmit={(e) => {
            e.preventDefault();
            onRunContentSearch(contentQuery);
          }}
          style={{ display: 'flex', gap: 4 }}
        >
          <input
            type="text"
            className="input"
            style={{ height: 26, fontSize: 11.5 }}
            placeholder="Search content (bounded)…"
            aria-label="Search file contents"
            value={contentQuery}
            onChange={(e) => setContentQuery(e.target.value)}
          />
          {contentSearchResult ? (
            <button
              type="button"
              className="btn btn-sm"
              onClick={() => {
                setContentQuery('');
                onClearContentSearch();
              }}
            >
              Clear
            </button>
          ) : (
            <button
              type="submit"
              className="btn btn-sm"
              disabled={!contentQuery.trim() || searchingContent}
            >
              {searchingContent ? '…' : 'Find'}
            </button>
          )}
        </form>
        {contentSearchResult && (
          <div style={{ fontSize: 11, color: 'var(--text-secondary)' }}>
            {contentSearchResult.matches.length} match(es) across {contentMatchPaths?.size ?? 0}{' '}
            file(s)
            {contentSearchResult.truncated ? ' (capped)' : ''}
          </div>
        )}

        <div className="preset-row" role="group" aria-label="Scope presets">
          {presets
            .filter((p) => p.show !== false)
            .map((p) => (
              <button
                key={p.id}
                type="button"
                className={`chip ${preset === p.id ? 'chip-active' : ''}`}
                aria-pressed={preset === p.id}
                onClick={() => onPresetChange(p.id)}
              >
                {p.label}
              </button>
            ))}
        </div>

        <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          <select
            className="select"
            style={{ height: 26, fontSize: 11.5, padding: '2px 6px' }}
            aria-label="Filter by language"
            value={languageFilter}
            onChange={(e) => onLanguageFilterChange(e.target.value)}
          >
            <option value="all">All languages ({scan.files.length})</option>
            {languageOptions.map(([lang, count]) => (
              <option key={lang} value={lang}>
                {languageLabel(lang as FileEntry['language'])} ({count})
              </option>
            ))}
          </select>
          <label className="toggle-row" style={{ whiteSpace: 'nowrap', fontSize: 11 }}>
            <input
              type="checkbox"
              checked={showExcluded}
              onChange={(e) => setShowExcluded(e.target.checked)}
            />
            Excluded ({scan.excluded.length})
          </label>
        </div>

        <div className="bulk-row">
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={() => onIncludeVisible(visibleEligiblePaths)}
            disabled={visibleEligiblePaths.length === 0}
          >
            All visible
          </button>
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={() => onInvertVisible(visibleEligiblePaths)}
            disabled={visibleEligiblePaths.length === 0}
          >
            Invert
          </button>
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={onExcludeAll}
            disabled={selectedPaths.size === 0}
          >
            Clear
          </button>
        </div>
      </div>

      <div
        ref={scrollRef}
        className="tree-scroll"
        role="tree"
        aria-label="Workspace file tree"
        onScroll={(e) => setScrollTop(e.currentTarget.scrollTop)}
      >
        {flatRows.length === 0 ? (
          <div className="empty-state">
            <span style={{ fontSize: 12 }}>No files match the current filter.</span>
          </div>
        ) : (
          <div style={{ height: totalHeight, position: 'relative' }}>
            <div style={{ transform: `translateY(${startIndex * ROW_HEIGHT}px)` }}>
              {visibleRows.map(
                ({ node, expanded, checkState, selectedCount, totalEligibleCount }) => {
                  const entry = node.entry;
                  const isExcludedFile = !node.isDir && entry && !entry.isEligible;
                  const isOverridden = !node.isDir && sessionOverridePaths.has(node.relPath);
                  const canOverride = Boolean(isExcludedFile && entry?.exclusion?.overridable);

                  return (
                    <div
                      key={node.id}
                      role="treeitem"
                      aria-level={node.depth + 1}
                      aria-expanded={node.isDir ? expanded : undefined}
                      aria-selected={checkState === 'checked'}
                      className={`tree-row ${isExcludedFile && !isOverridden ? 'tree-row-excluded' : ''}`}
                      style={{ paddingLeft: 8 + node.depth * 14 }}
                      title={
                        entry?.exclusion
                          ? `${entry.relPath}\nExcluded: ${entry.exclusion.reason}${entry.exclusion.ruleSource ? ` (${entry.exclusion.ruleSource})` : ''}`
                          : entry
                            ? `${entry.relPath} · ${formatBytes(entry.sizeBytes)} · ${entry.encoding ?? 'text'}`
                            : node.relPath
                      }
                      onClick={() => {
                        if (node.isDir) toggleExpandDir(node.relPath);
                        else if (entry?.isEligible || isOverridden) onToggleFile(node.relPath);
                      }}
                    >
                      <span className="tree-chevron">
                        {node.isDir ? (
                          expanded ? (
                            <ChevronDown size={12} />
                          ) : (
                            <ChevronRight size={12} />
                          )
                        ) : null}
                      </span>

                      <input
                        type="checkbox"
                        className="tree-check"
                        checked={checkState === 'checked'}
                        disabled={
                          (node.isDir && totalEligibleCount === 0) ||
                          (!node.isDir && isExcludedFile && !canOverride)
                        }
                        aria-label={`Select ${node.relPath}`}
                        ref={(el) => {
                          if (el) el.indeterminate = checkState === 'indeterminate';
                        }}
                        onClick={(e) => e.stopPropagation()}
                        onChange={() => {
                          if (node.isDir) {
                            const shouldSelect = checkState !== 'checked';
                            onToggleDir(node.eligibleDescendants, shouldSelect);
                          } else if (entry && isExcludedFile && canOverride) {
                            onOverrideExcluded(entry);
                          } else {
                            onToggleFile(node.relPath);
                          }
                        }}
                      />

                      {node.isDir ? (
                        expanded ? (
                          <FolderOpen size={13} style={{ color: 'var(--accent)', flexShrink: 0 }} />
                        ) : (
                          <Folder
                            size={13}
                            style={{ color: 'var(--text-secondary)', flexShrink: 0 }}
                          />
                        )
                      ) : entry?.isSecretPath ? (
                        <ShieldAlert size={13} style={{ color: 'var(--danger)', flexShrink: 0 }} />
                      ) : (
                        <FileCode2
                          size={13}
                          style={{
                            color: isExcludedFile ? 'var(--text-muted)' : 'var(--text-secondary)',
                            flexShrink: 0,
                          }}
                        />
                      )}

                      <span className="tree-name">{node.name}</span>

                      {!node.isDir && entry?.gitStatus && (
                        <button
                          type="button"
                          className="pill-mini pill-git"
                          style={{ cursor: 'pointer', borderWidth: 1 }}
                          title={`Git status: ${entry.gitStatus} (click to view diff)`}
                          onClick={(e) => {
                            e.stopPropagation();
                            onInspectFileDiff?.(entry.relPath);
                          }}
                        >
                          {entry.gitStatus === 'untracked'
                            ? 'U'
                            : entry.gitStatus === 'added'
                              ? 'A'
                              : 'M'}
                        </button>
                      )}

                      {!node.isDir && entry && entry.secretFindingCount > 0 && (
                        <span
                          className="pill-mini pill-secret"
                          title={`${entry.secretFindingCount} sensitive pattern(s) detected (redacted by default)`}
                        >
                          {entry.secretFindingCount}
                        </span>
                      )}

                      {isExcludedFile && !isOverridden && (
                        <span className="pill-mini pill-excluded">excl</span>
                      )}

                      {node.isDir && totalEligibleCount > 0 ? (
                        <span className="tree-meta">
                          {selectedCount}/{totalEligibleCount}
                        </span>
                      ) : entry && !node.isDir ? (
                        <span className="tree-meta">{formatBytes(entry.sizeBytes)}</span>
                      ) : null}
                    </div>
                  );
                },
              )}
            </div>
          </div>
        )}
      </div>

      <div className="tree-footer">
        <span>{selectedPaths.size} selected</span>
        <span>{formatBytes(selectedBytes)} raw</span>
      </div>
    </aside>
  );
}
