use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use super::atomic_write::write_atomic;
use super::hardware::fast_hardware_placeholder;
use super::release_mgr::InstalledVersionInfo;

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
    #[serde(default = "default_auto_update")]
    pub auto_update: bool,
}

fn default_auto_update() -> bool {
    true
}

impl AppSettings {
    pub fn activate_version(&mut self, id: &str, installed: &[InstalledVersionInfo]) -> bool {
        let Some(target) = installed.iter().find(|v| v.id == id) else {
            return false;
        };
        self.active_version = target.id.clone();
        self.active_backend = target.variant.clone();
        true
    }
}

/// Fixed location of `settings.json` (C-05).
///
/// This must never depend on the user-chosen data dir; otherwise the app has no
/// stable place to remember that choice. Portable mode keeps it next to the exe,
/// every other platform uses the OS config dir.
pub fn get_bootstrap_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
        && exe_dir.join(".portable").exists()
    {
        return exe_dir.to_path_buf();
    }

    if let Some(proj) = directories::BaseDirs::new() {
        let dir = proj.config_dir().join("llama-manager");
        let _ = std::fs::create_dir_all(&dir);
        return dir;
    }

    PathBuf::from(".llama-manager")
}

/// Result of loading settings plus the data dir that is actually usable now.
pub struct LoadedSettings {
    pub settings: AppSettings,
    /// Data dir used for this session; equals the bootstrap dir when the saved
    /// path is missing or unusable.
    pub data_dir: PathBuf,
    /// True when a non-empty saved `appDataDir` could not be used. The saved
    /// pointer stays in `settings.app_data_dir` so the next launch can retry it.
    pub data_dir_fallback: bool,
}

/// Resolves the configured data dir against the bootstrap dir.
///
/// Empty, missing, or unusable paths fall back to `bootstrap_dir`. A missing
/// path is never recreated: a deleted folder or an unmounted drive must not
/// silently come back as an empty data dir.
pub fn resolve_data_dir(bootstrap_dir: &Path, configured: &str) -> PathBuf {
    let trimmed = configured.trim();
    if trimmed.is_empty() {
        return bootstrap_dir.to_path_buf();
    }
    let candidate = data_dir_candidate(bootstrap_dir, trimmed);
    if candidate.is_dir() {
        candidate
    } else {
        bootstrap_dir.to_path_buf()
    }
}

fn data_dir_candidate(bootstrap_dir: &Path, configured: &str) -> PathBuf {
    let configured_path = Path::new(configured);
    if configured_path.is_absolute() {
        configured_path.to_path_buf()
    } else {
        bootstrap_dir.join(configured_path)
    }
}

pub fn load_settings(bootstrap_dir: &Path) -> LoadedSettings {
    let settings_path = bootstrap_dir.join("settings.json");
    let hw = fast_hardware_placeholder();

    let parsed = std::fs::read_to_string(&settings_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok());
    let configured = parsed
        .as_ref()
        .map(|p| p.app_data_dir.clone())
        .unwrap_or_default();
    let data_dir = resolve_data_dir(bootstrap_dir, &configured);
    let data_dir_fallback = !configured.trim().is_empty()
        && !data_dir_candidate(bootstrap_dir, configured.trim()).is_dir();
    let default_models_dir = data_dir.join("models");

    let mut settings = AppSettings {
        models_dir: default_models_dir.to_string_lossy().to_string(),
        app_data_dir: if configured.trim().is_empty() {
            data_dir.to_string_lossy().to_string()
        } else {
            configured
        },
        active_backend: hw.recommended_backend,
        active_version: String::new(),
        default_model: String::new(),
        auto_update: true,
    };

    if let Some(parsed) = parsed {
        if !parsed.models_dir.trim().is_empty() {
            settings.models_dir = parsed.models_dir;
        }
        if !parsed.active_backend.trim().is_empty() {
            settings.active_backend = parsed.active_backend;
        }
        settings.active_version = parsed.active_version;
        settings.default_model = parsed.default_model;
        settings.auto_update = parsed.auto_update;
    }

    let _ = std::fs::create_dir_all(&data_dir);
    let _ = std::fs::create_dir_all(&settings.models_dir);
    LoadedSettings {
        settings,
        data_dir,
        data_dir_fallback,
    }
}

/// Writes `settings.json` into `bootstrap_dir` only, so the data-dir pointer
/// survives restarts. Missing data dirs are not recreated here either.
pub fn save_settings(bootstrap_dir: &Path, settings: &AppSettings) -> Result<(), String> {
    let data_dir = resolve_data_dir(bootstrap_dir, &settings.app_data_dir);
    let _ = std::fs::create_dir_all(&data_dir);
    let _ = std::fs::create_dir_all(&settings.models_dir);
    std::fs::create_dir_all(bootstrap_dir).map_err(|e| e.to_string())?;
    let path = bootstrap_dir.join("settings.json");
    let data = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    write_atomic(&path, data.as_bytes()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "llama-manager-settings-{tag}-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn app_data_dir_survives_reload() {
        let bootstrap = temp_path("bootstrap");
        let data = temp_path("data");
        std::fs::create_dir_all(&data).unwrap();

        let mut loaded = load_settings(&bootstrap);
        assert_eq!(loaded.data_dir, bootstrap);
        assert!(!loaded.data_dir_fallback);
        assert_eq!(PathBuf::from(&loaded.settings.app_data_dir), bootstrap);
        loaded.settings.app_data_dir = data.to_string_lossy().to_string();
        save_settings(&bootstrap, &loaded.settings).unwrap();

        let reloaded = load_settings(&bootstrap);
        assert_eq!(reloaded.data_dir, data);
        assert!(!reloaded.data_dir_fallback);
        assert_eq!(PathBuf::from(&reloaded.settings.app_data_dir), data);
        assert!(bootstrap.join("settings.json").exists());
        assert!(!data.join("settings.json").exists());

        let _ = std::fs::remove_dir_all(&bootstrap);
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn save_settings_replaces_existing_file_completely() {
        let bootstrap = temp_path("bootstrap-atomic");
        let _ = std::fs::remove_dir_all(&bootstrap);
        std::fs::create_dir_all(&bootstrap).unwrap();
        std::fs::write(bootstrap.join("settings.json"), "x".repeat(4096)).unwrap();

        let mut loaded = load_settings(&bootstrap);
        loaded.settings.default_model = "chosen-model.gguf".into();
        save_settings(&bootstrap, &loaded.settings).unwrap();

        let saved = std::fs::read_to_string(bootstrap.join("settings.json")).unwrap();
        assert!(!saved.contains("xxxx"));
        let reloaded = load_settings(&bootstrap);
        assert_eq!(reloaded.settings.default_model, "chosen-model.gguf");
        let leftovers: Vec<_> = std::fs::read_dir(&bootstrap)
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp."))
            .collect();
        assert!(
            leftovers.is_empty(),
            "temp files left behind: {leftovers:?}"
        );

        let _ = std::fs::remove_dir_all(&bootstrap);
    }

    #[test]
    fn missing_data_dir_falls_back_without_recreating() {
        let bootstrap = temp_path("bootstrap-fallback");
        let _ = std::fs::remove_dir_all(&bootstrap);
        std::fs::create_dir_all(&bootstrap).unwrap();
        let configured = bootstrap.join("missing-data");
        let configured_str = configured.to_string_lossy().to_string();
        let resolved = resolve_data_dir(&bootstrap, &configured_str);
        assert_eq!(resolved, bootstrap);

        let mut loaded = load_settings(&bootstrap);
        loaded.settings.app_data_dir = configured_str.clone();
        save_settings(&bootstrap, &loaded.settings).unwrap();

        let reloaded = load_settings(&bootstrap);
        assert_eq!(reloaded.data_dir, bootstrap);
        assert!(reloaded.data_dir_fallback);
        // The saved pointer is kept so a reattached drive is used next launch.
        assert_eq!(PathBuf::from(&reloaded.settings.app_data_dir), configured);
        assert!(!configured.exists());

        // Once the path is usable again, the same pointer is picked up.
        std::fs::create_dir_all(&configured).unwrap();
        let retried = load_settings(&bootstrap);
        assert_eq!(retried.data_dir, configured);
        assert!(!retried.data_dir_fallback);

        let _ = std::fs::remove_dir_all(&bootstrap);
    }

    #[test]
    fn empty_app_data_dir_uses_bootstrap() {
        let bootstrap = temp_path("bootstrap-empty");
        let loaded = load_settings(&bootstrap);
        assert_eq!(loaded.data_dir, bootstrap);
        assert!(!loaded.data_dir_fallback);
        assert_eq!(PathBuf::from(&loaded.settings.app_data_dir), bootstrap);
        assert_eq!(
            PathBuf::from(&loaded.settings.models_dir),
            bootstrap.join("models")
        );
        let _ = std::fs::remove_dir_all(&bootstrap);
    }

    fn installed(id: &str, variant: &str) -> super::super::release_mgr::InstalledVersionInfo {
        super::super::release_mgr::InstalledVersionInfo {
            id: id.into(),
            tag: id
                .rsplit_once('-')
                .map(|(t, _)| t.to_string())
                .unwrap_or_default(),
            variant: variant.into(),
            variant_name: variant.into(),
            executable_path: String::new(),
            size_bytes: 0,
            size_display: String::new(),
            is_active: false,
        }
    }

    #[test]
    fn activate_version_sets_version_and_its_variant() {
        let installed = vec![
            installed("b1000-cuda", "cuda"),
            installed("b2000-vulkan", "vulkan"),
        ];
        let mut settings = AppSettings {
            models_dir: String::new(),
            app_data_dir: String::new(),
            active_backend: "cuda".into(),
            active_version: "b1000-cuda".into(),
            default_model: String::new(),
            auto_update: true,
        };
        assert!(settings.activate_version("b2000-vulkan", &installed));
        assert_eq!(settings.active_version, "b2000-vulkan");
        assert_eq!(settings.active_backend, "vulkan");
    }

    #[test]
    fn activate_unknown_version_changes_nothing() {
        let installed = vec![installed("b1000-cuda", "cuda")];
        let mut settings = AppSettings {
            models_dir: String::new(),
            app_data_dir: String::new(),
            active_backend: "cuda".into(),
            active_version: "b1000-cuda".into(),
            default_model: String::new(),
            auto_update: true,
        };
        assert!(!settings.activate_version("b9999-vulkan", &installed));
        assert!(!settings.activate_version("", &installed));
        assert_eq!(settings.active_version, "b1000-cuda");
        assert_eq!(settings.active_backend, "cuda");
    }

    #[test]
    fn auto_update_defaults_on_and_round_trips() {
        let bootstrap = temp_path("auto-update");
        let _ = std::fs::remove_dir_all(&bootstrap);
        std::fs::create_dir_all(&bootstrap).unwrap();
        std::fs::write(
            bootstrap.join("settings.json"),
            r#"{"modelsDir":"","appDataDir":"","activeBackend":"cpu"}"#,
        )
        .unwrap();

        let mut loaded = load_settings(&bootstrap);
        assert!(loaded.settings.auto_update);
        loaded.settings.auto_update = false;
        save_settings(&bootstrap, &loaded.settings).unwrap();
        assert!(!load_settings(&bootstrap).settings.auto_update);

        loaded.settings.auto_update = true;
        save_settings(&bootstrap, &loaded.settings).unwrap();
        assert!(load_settings(&bootstrap).settings.auto_update);

        let _ = std::fs::remove_dir_all(&bootstrap);
    }
}
