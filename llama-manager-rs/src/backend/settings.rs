use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use super::hardware::fast_hardware_placeholder;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub models_dir: String,
    pub app_data_dir: String,
    pub active_backend: String,
    #[serde(default)]
    pub active_version: String,
    #[serde(default)]
    pub default_model: String,
}

pub fn get_app_data_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            if exe_dir.join(".portable").exists() {
                return exe_dir.to_path_buf();
            }
        }
    }

    if let Some(proj) = directories::BaseDirs::new() {
        let dir = proj.config_dir().join("llama-manager");
        let _ = std::fs::create_dir_all(&dir);
        return dir;
    }

    PathBuf::from(".llama-manager")
}

pub fn load_settings(app_data_dir: &Path) -> AppSettings {
    let settings_path = app_data_dir.join("settings.json");
    let default_models_dir = app_data_dir.join("models");
    let _ = std::fs::create_dir_all(&default_models_dir);
    let hw = fast_hardware_placeholder();

    let mut settings = AppSettings {
        models_dir: default_models_dir.to_string_lossy().to_string(),
        app_data_dir: app_data_dir.to_string_lossy().to_string(),
        active_backend: hw.recommended_backend,
        active_version: String::new(),
        default_model: String::new(),
    };

    if let Ok(raw) = std::fs::read_to_string(&settings_path) {
        if let Ok(parsed) = serde_json::from_str::<AppSettings>(&raw) {
            if !parsed.models_dir.trim().is_empty() {
                settings.models_dir = parsed.models_dir;
            }
            if !parsed.active_backend.trim().is_empty() {
                settings.active_backend = parsed.active_backend;
            }
            settings.active_version = parsed.active_version;
            settings.default_model = parsed.default_model;
        }
    }

    settings.app_data_dir = app_data_dir.to_string_lossy().to_string();
    let _ = std::fs::create_dir_all(&settings.models_dir);
    settings
}

pub fn save_settings(app_data_dir: &Path, settings: &AppSettings) -> Result<(), String> {
    let _ = std::fs::create_dir_all(app_data_dir);
    let _ = std::fs::create_dir_all(&settings.models_dir);
    let path = app_data_dir.join("settings.json");
    let data = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(path, data).map_err(|e| e.to_string())
}
