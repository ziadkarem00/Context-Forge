import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open, save, ask } from '@tauri-apps/plugin-dialog';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import type {
  AppSettings,
  ContentSearchResult,
  ExportArtifact,
  ExportConfig,
  ExportFormat,
  SaveResult,
  ScanOptions,
  ScanProgress,
  ScanReport,
  SplitBundlePlan,
  SplitExportResult,
} from '../types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function pickFolderDialog(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const selected = await open({
    directory: true,
    multiple: false,
    title: 'Select repository folder',
  });
  return typeof selected === 'string' ? selected : null;
}

export async function pickSaveFileDialog(
  defaultName: string,
  format: ExportFormat,
): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const extMap: Record<ExportFormat, string[]> = {
    markdown: ['md'],
    xml: ['xml'],
    json: ['json'],
    plain_text: ['txt'],
  };
  const nameMap: Record<ExportFormat, string> = {
    markdown: 'Markdown Bundle',
    xml: 'XML Bundle',
    json: 'JSON Bundle',
    plain_text: 'Plain Text Bundle',
  };
  const selected = await save({
    title: 'Save context bundle',
    defaultPath: defaultName,
    filters: [{ name: nameMap[format], extensions: extMap[format] }],
  });
  return selected ?? null;
}

export async function pickOutputDirDialog(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const selected = await open({
    directory: true,
    multiple: false,
    title: 'Choose destination folder for split bundles',
  });
  return typeof selected === 'string' ? selected : null;
}

export async function confirmDialog(message: string, title = 'Confirm'): Promise<boolean> {
  if (!isTauriRuntime()) return window.confirm(message);
  return ask(message, { title, kind: 'warning' });
}

export async function copyTextToClipboard(text: string): Promise<void> {
  if (isTauriRuntime()) {
    await writeText(text);
    return;
  }
  await navigator.clipboard.writeText(text);
}

export async function getAppSettings(): Promise<AppSettings> {
  return invoke<AppSettings>('get_app_settings');
}

export async function updateAppSettings(settings: AppSettings): Promise<AppSettings> {
  return invoke<AppSettings>('update_app_settings', { settings });
}

export async function getSuggestedFilename(format: ExportFormat): Promise<string> {
  return invoke<string>('get_suggested_filename', { format });
}

export async function scanDirectory(path: string, options: ScanOptions): Promise<ScanReport> {
  return invoke<ScanReport>('scan_directory', { path, options });
}

export async function cancelScan(): Promise<void> {
  return invoke<void>('cancel_scan');
}

export async function cancelSearch(): Promise<void> {
  return invoke<void>('cancel_search');
}

export async function createAndOpenSampleRepo(options: ScanOptions): Promise<ScanReport> {
  return invoke<ScanReport>('create_and_open_sample_repo', { options });
}

export async function generatePreview(
  selectedPaths: string[],
  config: ExportConfig,
): Promise<ExportArtifact> {
  return invoke<ExportArtifact>('generate_preview', { selectedPaths, config });
}

export async function saveExportBundle(
  selectedPaths: string[],
  config: ExportConfig,
  destinationPath: string,
  overwrite: boolean,
  allowStale: boolean,
): Promise<SaveResult> {
  return invoke<SaveResult>('save_export_bundle', {
    selectedPaths,
    config,
    destinationPath,
    overwrite,
    allowStale,
  });
}

export async function previewSplitPlan(
  selectedPaths: string[],
  config: ExportConfig,
): Promise<SplitBundlePlan> {
  return invoke<SplitBundlePlan>('preview_split_plan', { selectedPaths, config });
}

export async function exportSplitBundles(
  selectedPaths: string[],
  config: ExportConfig,
  outputDir: string,
  overwrite: boolean,
): Promise<SplitExportResult> {
  return invoke<SplitExportResult>('export_split_bundles', {
    selectedPaths,
    config,
    outputDir,
    overwrite,
  });
}

export async function getGitDiff(relPath: string | null): Promise<string> {
  return invoke<string>('get_git_diff', { relPath });
}

export async function searchContents(query: string): Promise<ContentSearchResult> {
  return invoke<ContentSearchResult>('search_contents', { query });
}

export async function listenScanProgress(
  handler: (progress: ScanProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<ScanProgress>('scan-progress', (event) => handler(event.payload));
}
