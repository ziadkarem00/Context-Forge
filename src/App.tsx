import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import {
  cancelScan,
  confirmDialog,
  copyTextToClipboard,
  createAndOpenSampleRepo,
  exportSplitBundles,
  generatePreview,
  getAppSettings,
  getGitDiff,
  getSuggestedFilename,
  isTauriRuntime,
  listenScanProgress,
  pickFolderDialog,
  pickOutputDirDialog,
  pickSaveFileDialog,
  previewSplitPlan,
  saveExportBundle,
  scanDirectory,
  searchContents,
  updateAppSettings,
} from './api/tauriClient';
import { TopBar } from './components/TopBar';
import { OnboardingView } from './components/OnboardingView';
import { FileTreePanel } from './components/FileTreePanel';
import { PreviewPanel, type PreviewTab } from './components/PreviewPanel';
import { BudgetPanel } from './components/BudgetPanel';
import { StatusBar } from './components/StatusBar';
import { SettingsModal } from './components/SettingsModal';
import { ShortcutsModal } from './components/ShortcutsModal';
import type {
  AppSettings,
  ContentSearchResult,
  ExportArtifact,
  ExportConfig,
  FileEntry,
  PresetFilter,
  ScanOptions,
  ScanProgress,
  ScanReport,
  SplitBundlePlan,
} from './types';
import { formatBytes } from './utils/format';

const DEFAULT_SETTINGS: AppSettings = {
  schemaVersion: 1,
  theme: 'dark',
  defaultBudgetTokens: 32_000,
  defaultFormat: 'markdown',
  defaultTokenizer: 'heuristic_chars_div4',
  defaultMaxFileSizeBytes: 2 * 1024 * 1024,
  defaultRedactSecrets: true,
  respectGitignore: true,
  excludeDefaultDirs: true,
  excludeSecretPaths: true,
  customExcludeGlobs: [],
  recentFolders: [],
};

function settingsToScanOptions(s: AppSettings): ScanOptions {
  return {
    maxFileSizeBytes: s.defaultMaxFileSizeBytes,
    maxTotalEntries: 50_000,
    respectGitignore: s.respectGitignore,
    excludeDefaultDirs: s.excludeDefaultDirs,
    excludeSecretPaths: s.excludeSecretPaths,
    customExcludeGlobs: s.customExcludeGlobs,
    includeHidden: true,
    followSymlinks: false,
  };
}

function buildInitialConfig(s: AppSettings): ExportConfig {
  return {
    format: s.defaultFormat,
    contentMode: 'tree_and_contents',
    ordering: 'path',
    relevanceQuery: '',
    taskInstruction: '',
    includeMetadataHeader: true,
    includeFileStats: true,
    includeGitDiff: false,
    redactSecrets: s.defaultRedactSecrets,
    tokenizer: s.defaultTokenizer,
    budgetTokens: s.defaultBudgetTokens,
    truncationMode: 'none',
    maxLinesPerFile: 400,
    maxBytesPerFile: 32 * 1024,
    maxPreviewBytes: 512 * 1024,
    sessionOverridePaths: [],
  };
}

export function App() {
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [scan, setScan] = useState<ScanReport | null>(null);
  const [scanning, setScanning] = useState(false);
  const [scanProgress, setScanProgress] = useState<ScanProgress | null>(null);
  const [scanError, setScanError] = useState<string | null>(null);

  const [selectedPaths, setSelectedPaths] = useState<Set<string>>(new Set());
  const [sessionOverridePaths, setSessionOverridePaths] = useState<Set<string>>(new Set());

  const [search, setSearch] = useState('');
  const [preset, setPreset] = useState<PresetFilter>('all');
  const [languageFilter, setLanguageFilter] = useState('all');
  const [contentSearchResult, setContentSearchResult] = useState<ContentSearchResult | null>(null);
  const [searchingContent, setSearchingContent] = useState(false);

  const [config, setConfig] = useState<ExportConfig>(() => buildInitialConfig(DEFAULT_SETTINGS));
  const [artifact, setArtifact] = useState<ExportArtifact | null>(null);
  const [previewLoading, setPreviewLoading] = useState(false);
  const [previewError, setPreviewError] = useState<string | null>(null);
  const [splitPlan, setSplitPlan] = useState<SplitBundlePlan | null>(null);

  const [activeTab, setActiveTab] = useState<PreviewTab>('preview');
  const [gitDiffText, setGitDiffText] = useState<string | null>(null);
  const [gitDiffTarget, setGitDiffTarget] = useState<string | null>(null);
  const [gitDiffLoading, setGitDiffLoading] = useState(false);

  const [statusMessage, setStatusMessage] = useState(
    'Ready — choose a local repository folder or load the sample repo.',
  );
  const [copiedJustNow, setCopiedJustNow] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [showShortcuts, setShowShortcuts] = useState(false);
  const [isDragOver, setIsDragOver] = useState(false);

  const [leftWidth, setLeftWidth] = useState(290);
  const [rightWidth, setRightWidth] = useState(296);
  const [showLeftPanel, setShowLeftPanel] = useState(true);
  const [showRightPanel, setShowRightPanel] = useState(true);

  const previewSeqRef = useRef(0);

  // Sync theme attribute on document root
  useEffect(() => {
    document.documentElement.setAttribute('data-theme', settings.theme);
  }, [settings.theme]);

  // Responsive collapse when window is narrow
  useEffect(() => {
    const onResize = () => {
      if (window.innerWidth < 960) {
        setShowRightPanel(false);
      }
    };
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  // Load persisted local settings on mount
  useEffect(() => {
    if (!isTauriRuntime()) return;
    getAppSettings()
      .then((loaded) => {
        setSettings(loaded);
        setConfig((prev) => ({
          ...prev,
          format: loaded.defaultFormat,
          tokenizer: loaded.defaultTokenizer,
          budgetTokens: loaded.defaultBudgetTokens,
          redactSecrets: loaded.defaultRedactSecrets,
        }));
      })
      .catch(() => {
        // Keep safe defaults if settings file cannot be read
      });
  }, []);

  // Listen to batched scan progress events
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    listenScanProgress((p) => {
      setScanProgress(p);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const applyNewScanReport = useCallback(
    (report: ScanReport, preserveSelection: boolean) => {
      setScan(report);
      setScanError(null);
      setGitDiffText(null);
      setGitDiffTarget(null);
      setSplitPlan(null);
      setContentSearchResult(null);

      if (!preserveSelection) {
        setSessionOverridePaths(new Set());
        // Smart default: select up to 40 eligible files (or all if small repo)
        const initial = new Set<string>();
        const cap = report.files.length <= 40 ? report.files.length : 0;
        for (let i = 0; i < cap; i++) {
          initial.add(report.files[i].relPath);
        }
        setSelectedPaths(initial);
      } else {
        // Keep existing selections that still exist
        const eligibleSet = new Set(report.files.map((f) => f.relPath));
        setSelectedPaths((prev) => {
          const next = new Set<string>();
          for (const p of prev) {
            if (eligibleSet.has(p) || sessionOverridePaths.has(p)) {
              next.add(p);
            }
          }
          return next;
        });
      }

      setSettings((prev) => ({
        ...prev,
        recentFolders: [
          report.rootPath,
          ...prev.recentFolders.filter((r) => r !== report.rootPath),
        ].slice(0, 10),
      }));

      setStatusMessage(
        `Scanned ${report.rootName}: ${report.stats.eligibleFileCount} eligible, ${report.stats.excludedCount} excluded in ${report.stats.durationMs} ms`,
      );
    },
    [sessionOverridePaths],
  );

  const openAndScanPath = useCallback(
    async (folderPath: string, preserveSelection = false, overrideSettings?: AppSettings) => {
      const effectiveSettings = overrideSettings ?? settings;
      setScanning(true);
      setScanProgress(null);
      setScanError(null);
      try {
        const report = await scanDirectory(folderPath, settingsToScanOptions(effectiveSettings));
        applyNewScanReport(report, preserveSelection);
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        setScanError(msg);
        setStatusMessage(`Scan failed: ${msg}`);
      } finally {
        setScanning(false);
        setScanProgress(null);
      }
    },
    [settings, applyNewScanReport],
  );

  // Native Tauri drag-and-drop folder ingestion
  useEffect(() => {
    if (!isTauriRuntime()) return;
    let unlisten: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === 'enter' || event.payload.type === 'over') {
          setIsDragOver(true);
        } else if (event.payload.type === 'leave') {
          setIsDragOver(false);
        } else if (event.payload.type === 'drop') {
          setIsDragOver(false);
          const dropped = event.payload.paths?.[0];
          if (dropped) {
            void openAndScanPath(dropped, false);
          }
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    return () => {
      if (unlisten) unlisten();
    };
  }, [openAndScanPath]);

  const handlePickFolder = useCallback(async () => {
    const folder = await pickFolderDialog();
    if (folder) {
      await openAndScanPath(folder, false);
    }
  }, [openAndScanPath]);

  const handleOpenSample = useCallback(async () => {
    setScanning(true);
    setScanError(null);
    try {
      const report = await createAndOpenSampleRepo(settingsToScanOptions(settings));
      applyNewScanReport(report, false);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setScanError(msg);
      setStatusMessage(`Sample repo failed: ${msg}`);
    } finally {
      setScanning(false);
    }
  }, [settings, applyNewScanReport]);

  const handleRefresh = useCallback(async () => {
    if (!scan) return;
    await openAndScanPath(scan.rootPath, true);
  }, [scan, openAndScanPath]);

  const handleCancelScan = useCallback(async () => {
    await cancelScan().catch(() => {});
    setStatusMessage('Scan cancellation requested…');
  }, []);

  const effectiveConfig: ExportConfig = useMemo(
    () => ({
      ...config,
      sessionOverridePaths: Array.from(sessionOverridePaths),
    }),
    [config, sessionOverridePaths],
  );

  // Debounced live preview directly from Rust core (exact export bytes)
  useEffect(() => {
    if (!scan) {
      setArtifact(null);
      return;
    }
    const seq = ++previewSeqRef.current;
    const timer = window.setTimeout(async () => {
      setPreviewLoading(true);
      setPreviewError(null);
      try {
        const result = await generatePreview(Array.from(selectedPaths), effectiveConfig);
        if (previewSeqRef.current === seq) {
          setArtifact(result);
        }
      } catch (err) {
        if (previewSeqRef.current === seq) {
          setPreviewError(err instanceof Error ? err.message : String(err));
        }
      } finally {
        if (previewSeqRef.current === seq) {
          setPreviewLoading(false);
        }
      }
    }, 120);
    return () => window.clearTimeout(timer);
  }, [scan, selectedPaths, effectiveConfig]);

  const handleToggleFile = useCallback((relPath: string) => {
    setSelectedPaths((prev) => {
      const next = new Set(prev);
      if (next.has(relPath)) next.delete(relPath);
      else next.add(relPath);
      return next;
    });
  }, []);

  const handleToggleDir = useCallback((eligibleDescendants: string[], shouldSelect: boolean) => {
    setSelectedPaths((prev) => {
      const next = new Set(prev);
      for (const p of eligibleDescendants) {
        if (shouldSelect) next.add(p);
        else next.delete(p);
      }
      return next;
    });
  }, []);

  const handleOverrideExcluded = useCallback(
    async (entry: FileEntry) => {
      if (sessionOverridePaths.has(entry.relPath)) {
        setSessionOverridePaths((prev) => {
          const next = new Set(prev);
          next.delete(entry.relPath);
          return next;
        });
        setSelectedPaths((prev) => {
          const next = new Set(prev);
          next.delete(entry.relPath);
          return next;
        });
        return;
      }

      const warningText = entry.isSecretPath
        ? `WARNING: "${entry.relPath}" was blocked because it may contain secrets.\n\nOnly include it for this session if you are sure it is safe. Redaction stays enabled by default, but automated detection can miss secrets.`
        : `"${entry.relPath}" is normally excluded (${entry.exclusion?.reason ?? 'rule'}).\n\nInclude it for this session and repository only?`;

      const ok = await confirmDialog(warningText, 'Override Exclusion (Session Only)');
      if (!ok) return;

      setSessionOverridePaths((prev) => {
        const next = new Set(prev);
        next.add(entry.relPath);
        return next;
      });
      setSelectedPaths((prev) => {
        const next = new Set(prev);
        next.add(entry.relPath);
        return next;
      });
    },
    [sessionOverridePaths],
  );

  const handleCopy = useCallback(async () => {
    if (!artifact) return;
    try {
      await copyTextToClipboard(artifact.content);
      setCopiedJustNow(true);
      setStatusMessage(
        `Copied ${formatBytes(artifact.budget.totalBytes)} (~${artifact.budget.estimatedTokens} est. tokens) to clipboard.`,
      );
      window.setTimeout(() => setCopiedJustNow(false), 1800);
    } catch (err) {
      setStatusMessage(
        `Clipboard copy failed: ${err instanceof Error ? err.message : String(err)}`,
      );
    }
  }, [artifact]);

  const handleSave = useCallback(async () => {
    if (!scan || !artifact) return;
    let allowStale = false;
    if (artifact.staleChanges.length > 0) {
      const proceed = await confirmDialog(
        `${artifact.staleChanges.length} selected file(s) changed or were deleted since the last scan.\n\nCancel and click Refresh to regenerate an exact preview, or continue to save the latest disk contents?`,
        'Workspace Changed Since Scan',
      );
      if (!proceed) return;
      allowStale = true;
    }

    const defaultName = await getSuggestedFilename(config.format).catch(() => 'context-bundle.md');
    const dest = await pickSaveFileDialog(defaultName, config.format);
    if (!dest) return;

    try {
      const saved = await saveExportBundle(
        Array.from(selectedPaths),
        effectiveConfig,
        dest,
        true, // native save dialog already asked user before overwriting an existing file
        allowStale,
      );
      setStatusMessage(`Saved ${formatBytes(saved.bytesWritten)} to ${saved.path}`);
    } catch (err) {
      setStatusMessage(`Save failed: ${err instanceof Error ? err.message : String(err)}`);
    }
  }, [scan, artifact, config.format, selectedPaths, effectiveConfig]);

  const handleRequestSplitPreview = useCallback(async () => {
    if (!scan) return;
    try {
      const plan = await previewSplitPlan(Array.from(selectedPaths), effectiveConfig);
      setSplitPlan(plan);
      setStatusMessage(`Split plan ready: ${plan.totalParts} numbered bundle part(s).`);
    } catch (err) {
      setStatusMessage(`Split plan failed: ${err instanceof Error ? err.message : String(err)}`);
    }
  }, [scan, selectedPaths, effectiveConfig]);

  const handleExportSplit = useCallback(async () => {
    if (!scan || !artifact) return;
    const outDir = await pickOutputDirDialog();
    if (!outDir) return;
    try {
      const res = await exportSplitBundles(
        Array.from(selectedPaths),
        effectiveConfig,
        outDir,
        true,
      );
      setStatusMessage(`Exported ${res.totalFiles} file(s) (bundles + manifest) to ${outDir}`);
    } catch (err) {
      setStatusMessage(`Split export failed: ${err instanceof Error ? err.message : String(err)}`);
    }
  }, [scan, artifact, selectedPaths, effectiveConfig]);

  const handleLoadDiff = useCallback(async (relPath: string | null) => {
    setActiveTab('diff');
    setGitDiffTarget(relPath);
    setGitDiffLoading(true);
    try {
      const diff = await getGitDiff(relPath);
      setGitDiffText(diff);
    } catch (err) {
      setGitDiffText(
        `Unable to read Git diff: ${err instanceof Error ? err.message : String(err)}`,
      );
    } finally {
      setGitDiffLoading(false);
    }
  }, []);

  const handleRunContentSearch = useCallback(async (q: string) => {
    if (!q.trim()) {
      setContentSearchResult(null);
      return;
    }
    setSearchingContent(true);
    try {
      const res = await searchContents(q);
      setContentSearchResult(res);
      setStatusMessage(
        `Content search found ${res.matches.length} match(es) across ${res.filesSearched} searched file(s).`,
      );
    } catch (err) {
      setStatusMessage(
        `Content search failed: ${err instanceof Error ? err.message : String(err)}`,
      );
    } finally {
      setSearchingContent(false);
    }
  }, []);

  const handleSaveSettings = useCallback(async (next: AppSettings) => {
    setSettings(next);
    setShowSettings(false);
    setConfig((prev) => ({
      ...prev,
      format: next.defaultFormat,
      tokenizer: next.defaultTokenizer,
      redactSecrets: next.defaultRedactSecrets,
    }));
    if (isTauriRuntime()) {
      await updateAppSettings(next).catch(() => {});
    }
    setStatusMessage('Settings saved locally.');
  }, []);

  const handleToggleTheme = useCallback(() => {
    setSettings((prev) => {
      const next: AppSettings = { ...prev, theme: prev.theme === 'dark' ? 'light' : 'dark' };
      if (isTauriRuntime()) {
        void updateAppSettings(next).catch(() => {});
      }
      return next;
    });
  }, []);

  // Panel resize drag handlers
  const startResize = useCallback(
    (side: 'left' | 'right', startX: number) => {
      const initial = side === 'left' ? leftWidth : rightWidth;
      const onMove = (e: MouseEvent) => {
        const delta = e.clientX - startX;
        if (side === 'left') {
          setLeftWidth(Math.min(520, Math.max(210, initial + delta)));
        } else {
          setRightWidth(Math.min(480, Math.max(220, initial - delta)));
        }
      };
      const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
      };
      window.addEventListener('mousemove', onMove);
      window.addEventListener('mouseup', onUp);
    },
    [leftWidth, rightWidth],
  );

  // Global keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const isTyping =
        target?.tagName === 'INPUT' ||
        target?.tagName === 'TEXTAREA' ||
        target?.tagName === 'SELECT';

      if (e.key === 'Escape') {
        setShowSettings(false);
        setShowShortcuts(false);
        return;
      }
      if (e.ctrlKey && e.key.toLowerCase() === 'o') {
        e.preventDefault();
        void handlePickFolder();
      } else if (e.ctrlKey && e.key.toLowerCase() === 'r' && scan) {
        e.preventDefault();
        void handleRefresh();
      } else if (e.ctrlKey && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        document.getElementById('file-search-input')?.focus();
      } else if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'c' && artifact) {
        e.preventDefault();
        void handleCopy();
      } else if (e.ctrlKey && e.key.toLowerCase() === 's' && artifact) {
        e.preventDefault();
        void handleSave();
      } else if (e.ctrlKey && e.key === ',') {
        e.preventDefault();
        setShowSettings(true);
      } else if (e.key === '?' && !isTyping) {
        e.preventDefault();
        setShowShortcuts(true);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [handlePickFolder, handleRefresh, handleCopy, handleSave, scan, artifact]);

  const warningCount =
    (artifact?.warnings.length ?? 0) +
    (artifact?.staleChanges.length ?? 0) +
    (scan?.warnings.length ?? 0);

  return (
    <div className="app-shell">
      <TopBar
        scan={scan}
        scanning={scanning}
        theme={settings.theme}
        showLeftPanel={showLeftPanel}
        showRightPanel={showRightPanel}
        onToggleLeftPanel={() => setShowLeftPanel((v) => !v)}
        onToggleRightPanel={() => setShowRightPanel((v) => !v)}
        onOpenFolder={handlePickFolder}
        onRefresh={handleRefresh}
        onToggleTheme={handleToggleTheme}
        onOpenSettings={() => setShowSettings(true)}
        onOpenShortcuts={() => setShowShortcuts(true)}
      />

      {!scan ? (
        <OnboardingView
          recentFolders={settings.recentFolders}
          scanning={scanning}
          isDragOver={isDragOver}
          error={scanError}
          onOpenFolder={handlePickFolder}
          onOpenSample={handleOpenSample}
          onOpenRecent={(p) => void openAndScanPath(p, false)}
        />
      ) : (
        <main className="workspace">
          {showLeftPanel && (
            <>
              <FileTreePanel
                width={leftWidth}
                scan={scan}
                selectedPaths={selectedPaths}
                sessionOverridePaths={sessionOverridePaths}
                search={search}
                preset={preset}
                languageFilter={languageFilter}
                contentSearchResult={contentSearchResult}
                searchingContent={searchingContent}
                onSearchChange={setSearch}
                onRunContentSearch={(q) => void handleRunContentSearch(q)}
                onClearContentSearch={() => setContentSearchResult(null)}
                onPresetChange={setPreset}
                onLanguageFilterChange={setLanguageFilter}
                onToggleFile={handleToggleFile}
                onToggleDir={handleToggleDir}
                onOverrideExcluded={(e) => void handleOverrideExcluded(e)}
                onIncludeVisible={(paths) =>
                  setSelectedPaths((prev) => {
                    const next = new Set(prev);
                    for (const p of paths) next.add(p);
                    return next;
                  })
                }
                onInvertVisible={(paths) =>
                  setSelectedPaths((prev) => {
                    const next = new Set(prev);
                    for (const p of paths) {
                      if (next.has(p)) next.delete(p);
                      else next.add(p);
                    }
                    return next;
                  })
                }
                onExcludeAll={() => setSelectedPaths(new Set())}
                onInspectFileDiff={(rel) => void handleLoadDiff(rel)}
              />
              <div
                className="resizer"
                role="separator"
                aria-orientation="vertical"
                aria-label="Resize files panel"
                onMouseDown={(e) => startResize('left', e.clientX)}
              />
            </>
          )}

          <PreviewPanel
            activeTab={activeTab}
            onTabChange={setActiveTab}
            scan={scan}
            artifact={artifact}
            previewLoading={previewLoading}
            previewError={previewError}
            gitDiffText={gitDiffText}
            gitDiffTarget={gitDiffTarget}
            gitDiffLoading={gitDiffLoading}
            sessionOverridePaths={sessionOverridePaths}
            onRefresh={() => void handleRefresh()}
            onDeselectFile={handleToggleFile}
            onOverrideExcluded={(e) => void handleOverrideExcluded(e)}
            onLoadRepoDiff={() => void handleLoadDiff(null)}
          />

          {showRightPanel && (
            <>
              <div
                className="resizer resizer-right"
                role="separator"
                aria-orientation="vertical"
                aria-label="Resize budget panel"
                onMouseDown={(e) => startResize('right', e.clientX)}
              />
              <BudgetPanel
                width={rightWidth}
                config={config}
                artifact={artifact}
                splitPlan={splitPlan}
                isGitRepo={scan.git.isGitRepo}
                onConfigChange={(patch) => setConfig((prev) => ({ ...prev, ...patch }))}
                onExcludePaths={(paths) =>
                  setSelectedPaths((prev) => {
                    const next = new Set(prev);
                    for (const p of paths) next.delete(p);
                    return next;
                  })
                }
                onRequestSplitPreview={() => void handleRequestSplitPreview()}
              />
            </>
          )}
        </main>
      )}

      <StatusBar
        scanning={scanning}
        progress={scanProgress}
        statusMessage={statusMessage}
        warningCount={warningCount}
        hasArtifact={Boolean(artifact && artifact.orderedFiles.length > 0)}
        hasStaleChanges={Boolean(artifact && artifact.staleChanges.length > 0)}
        onCancelScan={() => void handleCancelScan()}
        onCopy={() => void handleCopy()}
        onSave={() => void handleSave()}
        onExportSplit={() => void handleExportSplit()}
        copiedJustNow={copiedJustNow}
        onOpenWarningsTab={() => setActiveTab('warnings')}
      />

      {showSettings && (
        <SettingsModal
          settings={settings}
          onClose={() => setShowSettings(false)}
          onSave={(next) => void handleSaveSettings(next)}
        />
      )}

      {showShortcuts && <ShortcutsModal onClose={() => setShowShortcuts(false)} />}
    </div>
  );
}
export default App;
