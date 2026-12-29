use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{ForgeError, ForgeResult};
use crate::exporter::save_artifact_atomic;
use crate::model::{AppSettings, SETTINGS_SCHEMA_VERSION};

pub fn default_settings_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("context-forge").join("settings.json"))
}

pub fn load_settings_from_path(path: &Path) -> AppSettings {
    let Ok(raw) = fs::read_to_string(path) else {
        return AppSettings::default();
    };
    let mut parsed: AppSettings = serde_json::from_str(&raw).unwrap_or_default();
    parsed.schema_version = SETTINGS_SCHEMA_VERSION;
    if parsed.theme != "dark" && parsed.theme != "light" {
        parsed.theme = "dark".to_string();
    }
    if parsed.default_budget_tokens == 0 {
        parsed.default_budget_tokens = 32_000;
    }
    parsed.recent_folders.truncate(10);
    parsed
}

pub fn save_settings_to_path(path: &Path, settings: &AppSettings) -> ForgeResult<()> {
    let mut sanitized = settings.clone();
    sanitized.schema_version = SETTINGS_SCHEMA_VERSION;
    sanitized.recent_folders.truncate(10);
    let json = serde_json::to_string_pretty(&sanitized)
        .map_err(|e| ForgeError::Serialization(e.to_string()))?;
    save_artifact_atomic(path, &format!("{json}\n"), true)?;
    Ok(())
}

pub fn load_settings() -> AppSettings {
    default_settings_path()
        .map(|p| load_settings_from_path(&p))
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> ForgeResult<()> {
    let path = default_settings_path()
        .ok_or_else(|| ForgeError::Config("Could not determine local config directory".into()))?;
    save_settings_to_path(&path, settings)
}
