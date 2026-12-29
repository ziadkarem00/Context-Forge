use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use context_forge_core::exporter::{
    build_export_artifact, compute_split_plan, save_artifact_atomic, save_split_bundles,
    suggested_export_filename,
};
use context_forge_core::git_info::get_readonly_diff;
use context_forge_core::model::{
    AppSettings, ContentSearchResult, ExportArtifact, ExportConfig, ExportFormat, ScanOptions,
    ScanProgress, ScanReport, SplitBundlePlan,
};
use context_forge_core::sample::create_sample_repository;
use context_forge_core::scanner::{scan_workspace, search_file_contents};
use context_forge_core::security::validate_workspace_root;
use context_forge_core::settings::{load_settings, save_settings};

pub struct AppState {
    pub active_root: Mutex<Option<PathBuf>>,
    pub last_scan: Mutex<Option<ScanReport>>,
    pub scan_cancel: Mutex<Arc<AtomicBool>>,
    pub search_cancel: Mutex<Arc<AtomicBool>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_root: Mutex::new(None),
            last_scan: Mutex::new(None),
            scan_cancel: Mutex::new(Arc::new(AtomicBool::new(false))),
            search_cancel: Mutex::new(Arc::new(AtomicBool::new(false))),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    pub path: String,
    pub bytes_written: u64,
    pub sha256: String,
    pub stale_detected: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitExportResult {
    pub files: Vec<String>,
    pub total_files: usize,
}

fn require_active_scan(state: &State<'_, AppState>) -> Result<(PathBuf, ScanReport), String> {
    let root = state
        .active_root
        .lock()
        .map_err(|_| "State lock error".to_string())?
        .clone()
        .ok_or_else(|| "No repository folder is currently open".to_string())?;
    let report = state
        .last_scan
        .lock()
        .map_err(|_| "State lock error".to_string())?
        .clone()
        .ok_or_else(|| "Workspace has not been scanned yet".to_string())?;
    Ok((root, report))
}

#[tauri::command]
pub fn get_app_settings() -> AppSettings {
    load_settings()
}

#[tauri::command]
pub fn update_app_settings(settings: AppSettings) -> Result<AppSettings, String> {
    save_settings(&settings).map_err(|e| e.to_string())?;
    Ok(settings)
}

#[tauri::command]
pub fn get_suggested_filename(format: ExportFormat, state: State<'_, AppState>) -> String {
    let root_name = state
        .last_scan
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|r| r.root_name.clone()))
        .unwrap_or_else(|| "context".to_string());
    suggested_export_filename(&root_name, format)
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, AppState>) -> Result<(), String> {
    let flag = state
        .scan_cancel
        .lock()
        .map_err(|_| "State lock error".to_string())?
        .clone();
    flag.store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub fn cancel_search(state: State<'_, AppState>) -> Result<(), String> {
    let flag = state
        .search_cancel
        .lock()
        .map_err(|_| "State lock error".to_string())?
        .clone();
    flag.store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub async fn scan_directory(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    options: ScanOptions,
) -> Result<ScanReport, String> {
    let canonical = validate_workspace_root(Path::new(&path)).map_err(|e| e.to_string())?;

    // Cancel any previous running scan and swap in a fresh flag
    let cancel_flag = Arc::new(AtomicBool::new(false));
    {
        let mut guard = state
            .scan_cancel
            .lock()
            .map_err(|_| "State lock error".to_string())?;
        guard.store(true, Ordering::Relaxed);
        *guard = cancel_flag.clone();
    }

    let app_clone = app.clone();
    let canonical_clone = canonical.clone();
    let report = tokio::task::spawn_blocking(move || {
        scan_workspace(
            &canonical_clone,
            &options,
            &cancel_flag,
            |progress: ScanProgress| {
                let _ = app_clone.emit("scan-progress", progress);
            },
        )
    })
    .await
    .map_err(|e| format!("Scan task failed: {e}"))?
    .map_err(|e| e.to_string())?;

    {
        let mut root_guard = state
            .active_root
            .lock()
            .map_err(|_| "State lock error".to_string())?;
        *root_guard = Some(canonical);
    }
    {
        let mut scan_guard = state
            .last_scan
            .lock()
            .map_err(|_| "State lock error".to_string())?;
        *scan_guard = Some(report.clone());
    }

    // Persist recent folder safely
    let mut settings = load_settings();
    settings.recent_folders.retain(|f| f != &report.root_path);
    settings.recent_folders.insert(0, report.root_path.clone());
    settings.recent_folders.truncate(10);
    let _ = save_settings(&settings);

    Ok(report)
}

#[tauri::command]
pub async fn create_and_open_sample_repo(
    app: AppHandle,
    state: State<'_, AppState>,
    options: ScanOptions,
) -> Result<ScanReport, String> {
    let sample_parent = std::env::temp_dir().join("context-forge-samples");
    let sample_root = tokio::task::spawn_blocking(move || create_sample_repository(&sample_parent))
        .await
        .map_err(|e| format!("Sample creation task failed: {e}"))?
        .map_err(|e| e.to_string())?;

    scan_directory(app, state, sample_root.display().to_string(), options).await
}

#[tauri::command]
pub async fn generate_preview(
    state: State<'_, AppState>,
    selected_paths: Vec<String>,
    mut config: ExportConfig,
) -> Result<ExportArtifact, String> {
    let (root, scan) = require_active_scan(&state)?;

    if config.include_git_diff && scan.git.is_git_repo && config.git_diff_text.is_none() {
        let root_for_git = root.clone();
        if let Ok(Ok(diff)) =
            tokio::task::spawn_blocking(move || get_readonly_diff(&root_for_git, None, 128 * 1024))
                .await
        {
            config.git_diff_text = Some(diff);
        }
    }

    tokio::task::spawn_blocking(move || {
        build_export_artifact(&root, &scan, &selected_paths, &config)
    })
    .await
    .map_err(|e| format!("Preview task failed: {e}"))?
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_export_bundle(
    state: State<'_, AppState>,
    selected_paths: Vec<String>,
    mut config: ExportConfig,
    destination_path: String,
    overwrite: bool,
    allow_stale: bool,
) -> Result<SaveResult, String> {
    let (root, scan) = require_active_scan(&state)?;
    let dest = PathBuf::from(&destination_path);

    if config.include_git_diff && scan.git.is_git_repo && config.git_diff_text.is_none() {
        let root_for_git = root.clone();
        if let Ok(Ok(diff)) =
            tokio::task::spawn_blocking(move || get_readonly_diff(&root_for_git, None, 128 * 1024))
                .await
        {
            config.git_diff_text = Some(diff);
        }
    }

    tokio::task::spawn_blocking(move || -> Result<SaveResult, String> {
        let artifact = build_export_artifact(&root, &scan, &selected_paths, &config)
            .map_err(|e| e.to_string())?;
        let stale = !artifact.stale_changes.is_empty();
        if stale && !allow_stale {
            return Err(format!(
                "Stale snapshot: {} file(s) changed or disappeared since last scan. Refresh the workspace to ensure preview matches export.",
                artifact.stale_changes.len()
            ));
        }
        let bytes_written = save_artifact_atomic(&dest, &artifact.content, overwrite)
            .map_err(|e| e.to_string())?;
        Ok(SaveResult {
            path: dest.display().to_string(),
            bytes_written,
            sha256: artifact.content_sha256,
            stale_detected: stale,
        })
    })
    .await
    .map_err(|e| format!("Save task failed: {e}"))?
}

#[tauri::command]
pub async fn preview_split_plan(
    state: State<'_, AppState>,
    selected_paths: Vec<String>,
    config: ExportConfig,
) -> Result<SplitBundlePlan, String> {
    let (root, scan) = require_active_scan(&state)?;
    tokio::task::spawn_blocking(move || {
        let artifact = build_export_artifact(&root, &scan, &selected_paths, &config)
            .map_err(|e| e.to_string())?;
        Ok(compute_split_plan(&artifact, config.budget_tokens))
    })
    .await
    .map_err(|e| format!("Split plan task failed: {e}"))?
}

#[tauri::command]
pub async fn export_split_bundles(
    state: State<'_, AppState>,
    selected_paths: Vec<String>,
    config: ExportConfig,
    output_dir: String,
    overwrite: bool,
) -> Result<SplitExportResult, String> {
    let (root, scan) = require_active_scan(&state)?;
    let out = PathBuf::from(&output_dir);
    tokio::task::spawn_blocking(move || {
        let files = save_split_bundles(&root, &scan, &selected_paths, &config, &out, overwrite)
            .map_err(|e| e.to_string())?;
        let total_files = files.len();
        Ok(SplitExportResult { files, total_files })
    })
    .await
    .map_err(|e| format!("Split export task failed: {e}"))?
}

#[tauri::command]
pub async fn get_git_diff(
    state: State<'_, AppState>,
    rel_path: Option<String>,
) -> Result<String, String> {
    let (root, scan) = require_active_scan(&state)?;
    if !scan.git.is_git_repo {
        return Err("Current workspace is not a Git repository".to_string());
    }
    tokio::task::spawn_blocking(move || {
        get_readonly_diff(&root, rel_path.as_deref(), 256 * 1024).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Git diff task failed: {e}"))?
}

#[tauri::command]
pub async fn search_contents(
    state: State<'_, AppState>,
    query: String,
) -> Result<ContentSearchResult, String> {
    let (root, scan) = require_active_scan(&state)?;
    let cancel_flag = Arc::new(AtomicBool::new(false));
    {
        let mut guard = state
            .search_cancel
            .lock()
            .map_err(|_| "State lock error".to_string())?;
        guard.store(true, Ordering::Relaxed);
        *guard = cancel_flag.clone();
    }
    let eligible_paths: Vec<String> = scan.files.iter().map(|f| f.rel_path.clone()).collect();

    tokio::task::spawn_blocking(move || {
        search_file_contents(&root, &eligible_paths, &query, 200, 1_500, &cancel_flag)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Content search task failed: {e}"))?
}
