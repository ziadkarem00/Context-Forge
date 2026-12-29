import { describe, expect, it, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { App } from '../App';
import { buildFileTree, filterFiles, flattenTree } from '../utils/tree';
import { formatBytes, formatTokensCompact } from '../utils/format';
import { BudgetPanel } from '../components/BudgetPanel';
import type { ExportArtifact, ExportConfig, FileEntry } from '../types';

function makeEntry(overrides: Partial<FileEntry>): FileEntry {
  const relPath = overrides.relPath ?? 'src/main.rs';
  return {
    relPath,
    name: relPath.split('/').pop() ?? relPath,
    extension: relPath.includes('.') ? (relPath.split('.').pop() ?? null) : null,
    language: 'rust',
    role: 'source',
    sizeBytes: 120,
    modifiedUnixMs: 1_700_000_000_000,
    encoding: 'utf-8',
    lineCount: 10,
    isDir: false,
    isEligible: true,
    isSecretPath: false,
    secretFindingCount: 0,
    exclusion: null,
    gitStatus: null,
    snapshot: { sizeBytes: 120, modifiedUnixMs: 1_700_000_000_000, contentSha256: 'abc' },
    approxTokens: 30,
    ...overrides,
  };
}

describe('tree & filter helpers', () => {
  it('filters by preset, language, and search without losing structure', () => {
    const files: FileEntry[] = [
      makeEntry({ relPath: 'src/main.rs', language: 'rust', role: 'source' }),
      makeEntry({ relPath: 'tests/main_test.rs', language: 'rust', role: 'test' }),
      makeEntry({ relPath: 'README.md', language: 'markdown', role: 'doc', extension: 'md' }),
      makeEntry({
        relPath: 'src/changed.ts',
        language: 'type_script',
        role: 'source',
        extension: 'ts',
        gitStatus: 'modified',
      }),
    ];

    expect(filterFiles(files, '', 'source', 'all', null).map((f) => f.relPath)).toEqual([
      'src/main.rs',
      'src/changed.ts',
    ]);
    expect(filterFiles(files, '', 'changed', 'all', null).map((f) => f.relPath)).toEqual([
      'src/changed.ts',
    ]);
    expect(filterFiles(files, 'readme', 'all', 'all', null).map((f) => f.relPath)).toEqual([
      'README.md',
    ]);
    expect(filterFiles(files, '', 'all', 'type_script', null).map((f) => f.relPath)).toEqual([
      'src/changed.ts',
    ]);
  });

  it('computes tri-state folder checkboxes accurately', () => {
    const files = [makeEntry({ relPath: 'src/a.rs' }), makeEntry({ relPath: 'src/b.rs' })];
    const tree = buildFileTree(files);
    const partial = flattenTree(tree, new Set(['src']), new Set(['src/a.rs']), false);
    expect(partial[0].checkState).toBe('indeterminate');
    expect(partial[0].selectedCount).toBe(1);
    expect(partial[0].totalEligibleCount).toBe(2);

    const all = flattenTree(tree, new Set(['src']), new Set(['src/a.rs', 'src/b.rs']), false);
    expect(all[0].checkState).toBe('checked');
  });
});

describe('format helpers', () => {
  it('formats bytes and compact token counts clearly', () => {
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(2048)).toBe('2.0 KB');
    expect(formatTokensCompact(32000)).toBe('32.0k');
    expect(formatTokensCompact(450)).toBe('450');
  });
});

describe('BudgetPanel', () => {
  it('renders over-budget state and applies exclusion recommendation', () => {
    const onConfigChange = vi.fn();
    const onExcludePaths = vi.fn();
    const onRequestSplitPreview = vi.fn();

    const config: ExportConfig = {
      format: 'markdown',
      contentMode: 'tree_and_contents',
      ordering: 'path',
      relevanceQuery: '',
      taskInstruction: '',
      includeMetadataHeader: true,
      includeFileStats: true,
      includeGitDiff: false,
      redactSecrets: true,
      tokenizer: 'heuristic_chars_div4',
      budgetTokens: 8000,
      truncationMode: 'none',
      maxLinesPerFile: 400,
      maxBytesPerFile: 32768,
      maxPreviewBytes: 512000,
      sessionOverridePaths: [],
    };

    const artifact: ExportArtifact = {
      schemaVersion: 1,
      format: 'markdown',
      content: 'x',
      previewContent: 'x',
      previewTruncated: false,
      contentSha256: 'deadbeef',
      orderedFiles: [],
      redactionFindings: [],
      truncations: [],
      warnings: [],
      staleChanges: [],
      budget: {
        fileContentBytes: 36000,
        overheadBytes: 1000,
        totalBytes: 37000,
        totalChars: 37000,
        estimatedTokens: 9250,
        contentTokens: 9000,
        overheadTokens: 250,
        budgetTokens: 8000,
        overBudget: true,
        utilizationPct: 115.6,
        tokenizerMode: 'heuristic_chars_div4',
        tokenizerLabel: 'Approx. chars/4 heuristic',
        isApproximate: true,
        selectedFileCount: 2,
      },
      recommendations: [
        {
          id: 'exclude-largest',
          kind: 'exclude_paths',
          title: 'Exclude 1 largest file(s)',
          description: 'Removes the largest file.',
          potentialTokenReduction: 2000,
          targetPaths: ['src/big.rs'],
        },
      ],
      comparison: null,
      relevanceExplanations: [],
      redactionDisclaimer: 'Best effort.',
    };

    render(
      <BudgetPanel
        width={300}
        config={config}
        artifact={artifact}
        splitPlan={null}
        isGitRepo={false}
        onConfigChange={onConfigChange}
        onExcludePaths={onExcludePaths}
        onRequestSplitPreview={onRequestSplitPreview}
      />,
    );

    expect(screen.getByText(/Over budget by/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Apply exclusion' }));
    expect(onExcludePaths).toHaveBeenCalledWith(['src/big.rs']);

    fireEvent.click(screen.getByRole('button', { name: 'JSON' }));
    expect(onConfigChange).toHaveBeenCalledWith({ format: 'json' });
  });
});

describe('App onboarding & privacy', () => {
  it('renders onboarding offline without calling fetch and opens shortcuts via keyboard', () => {
    const fetchSpy = vi.spyOn(globalThis, 'fetch');
    render(<App />);

    expect(screen.getByRole('heading', { name: 'Context Forge' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Choose Folder' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Load Sample Repo' })).toBeInTheDocument();
    expect(fetchSpy).not.toHaveBeenCalled();

    fireEvent.keyDown(window, { key: '?' });
    expect(screen.getByRole('dialog', { name: 'Keyboard Shortcuts' })).toBeInTheDocument();

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByRole('dialog', { name: 'Keyboard Shortcuts' })).not.toBeInTheDocument();

    fetchSpy.mockRestore();
  });
});
