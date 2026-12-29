import type { FileEntry, PresetFilter } from '../types';

export interface TreeNode {
  id: string;
  name: string;
  relPath: string;
  isDir: boolean;
  depth: number;
  entry?: FileEntry;
  children: TreeNode[];
  eligibleDescendants: string[];
}

export interface FlattenedRow {
  node: TreeNode;
  expanded: boolean;
  checkState: 'checked' | 'unchecked' | 'indeterminate';
  selectedCount: number;
  totalEligibleCount: number;
}

export function matchesPreset(entry: FileEntry, preset: PresetFilter): boolean {
  switch (preset) {
    case 'all':
    case 'custom':
      return true;
    case 'source':
      return entry.role === 'source';
    case 'tests':
      return entry.role === 'test';
    case 'docs':
      return entry.role === 'doc';
    case 'config':
      return entry.role === 'config' && !entry.isSecretPath;
    case 'changed':
      return entry.gitStatus !== null;
  }
}

export function filterFiles(
  files: FileEntry[],
  search: string,
  preset: PresetFilter,
  languageFilter: string,
  contentMatchPaths: Set<string> | null,
): FileEntry[] {
  const q = search.trim().toLowerCase();
  return files.filter((f) => {
    if (!matchesPreset(f, preset)) return false;
    if (languageFilter !== 'all' && f.language !== languageFilter) return false;
    if (contentMatchPaths && !contentMatchPaths.has(f.relPath)) return false;
    if (q) {
      return f.relPath.toLowerCase().includes(q) || (f.extension ?? '').includes(q);
    }
    return true;
  });
}

export function buildFileTree(entries: FileEntry[]): TreeNode[] {
  interface MutableNode {
    id: string;
    name: string;
    relPath: string;
    isDir: boolean;
    entry?: FileEntry;
    children: Map<string, MutableNode>;
  }

  const root = new Map<string, MutableNode>();

  for (const entry of entries) {
    const parts = entry.relPath.split('/').filter(Boolean);
    let current = root;
    let runningPath = '';
    for (let i = 0; i < parts.length; i++) {
      const part = parts[i];
      runningPath = runningPath ? `${runningPath}/${part}` : part;
      const isLast = i === parts.length - 1;
      let existing = current.get(part);
      if (!existing) {
        existing = {
          id: isLast && !entry.isDir ? `file:${runningPath}` : `dir:${runningPath}`,
          name: part,
          relPath: runningPath,
          isDir: !isLast || entry.isDir,
          entry: isLast ? entry : undefined,
          children: new Map(),
        };
        current.set(part, existing);
      } else if (isLast) {
        existing.entry = entry;
      }
      current = existing.children;
    }
  }

  function finalize(map: Map<string, MutableNode>, depth: number): TreeNode[] {
    const nodes = Array.from(map.values()).map((m) => {
      const children = finalize(m.children, depth + 1);
      const eligibleDescendants: string[] = [];
      if (!m.isDir && m.entry?.isEligible) {
        eligibleDescendants.push(m.relPath);
      }
      for (const c of children) {
        eligibleDescendants.push(...c.eligibleDescendants);
      }
      return {
        id: m.id,
        name: m.name,
        relPath: m.relPath,
        isDir: m.isDir,
        depth,
        entry: m.entry,
        children,
        eligibleDescendants,
      };
    });
    nodes.sort((a, b) => {
      if (a.isDir !== b.isDir) return a.isDir ? -1 : 1;
      return a.name.localeCompare(b.name, undefined, { sensitivity: 'base' });
    });
    return nodes;
  }

  return finalize(root, 0);
}

export function flattenTree(
  nodes: TreeNode[],
  expandedDirs: Set<string>,
  selectedPaths: Set<string>,
  autoExpandAll: boolean,
): FlattenedRow[] {
  const out: FlattenedRow[] = [];

  function walk(list: TreeNode[]) {
    for (const node of list) {
      const expanded = autoExpandAll || expandedDirs.has(node.relPath);
      let selectedCount = 0;
      const totalEligibleCount = node.eligibleDescendants.length;
      if (!node.isDir) {
        selectedCount = selectedPaths.has(node.relPath) ? 1 : 0;
      } else {
        for (const p of node.eligibleDescendants) {
          if (selectedPaths.has(p)) selectedCount++;
        }
      }
      const checkState: FlattenedRow['checkState'] =
        totalEligibleCount === 0
          ? selectedCount > 0
            ? 'checked'
            : 'unchecked'
          : selectedCount === 0
            ? 'unchecked'
            : selectedCount === totalEligibleCount
              ? 'checked'
              : 'indeterminate';

      out.push({ node, expanded, checkState, selectedCount, totalEligibleCount });
      if (node.isDir && expanded) {
        walk(node.children);
      }
    }
  }

  walk(nodes);
  return out;
}

export function collectAllDirPaths(nodes: TreeNode[]): Set<string> {
  const set = new Set<string>();
  function walk(list: TreeNode[]) {
    for (const n of list) {
      if (n.isDir) {
        set.add(n.relPath);
        walk(n.children);
      }
    }
  }
  walk(nodes);
  return set;
}
