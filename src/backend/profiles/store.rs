use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::backend::atomic_write::write_atomic;
use crate::backend::server_mgr::ServerConfig;

pub const DEFAULT_PROFILE_ID: &str = "default";
pub const DEFAULT_PROFILE_NAME: &str = "Default";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelProfile {
    pub id: String,
    pub name: String,
    #[serde(default, rename = "default")]
    pub is_default: bool,
    pub config: ServerConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelProfiles {
    pub active_id: String,
    pub profiles: Vec<ModelProfile>,
}

impl ModelProfiles {
    pub fn active_profile(&self) -> &ModelProfile {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_id)
            .or_else(|| self.profiles.iter().find(|p| p.is_default))
            .unwrap_or(&self.profiles[0])
    }

    pub fn active_config(&self) -> ServerConfig {
        self.active_profile().config.clone()
    }

    pub fn set_active_config(&mut self, cfg: &ServerConfig) {
        if let Some(profile) = self.profiles.iter_mut().find(|p| p.id == self.active_id) {
            profile.config = cfg.clone();
        }
    }
}

pub fn model_config_path(app_data_dir: &Path, model_path: &Path) -> PathBuf {
    let configs_dir = app_data_dir.join("configs");
    let _ = fs::create_dir_all(&configs_dir);
    let base = model_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("default");
    configs_dir.join(format!("{base}.json"))
}

fn normalize_profiles(set: &mut ModelProfiles, model_path: &Path) {
    let mut seen_default = false;
    for profile in &mut set.profiles {
        if profile.is_default {
            if seen_default {
                profile.is_default = false;
            } else {
                seen_default = true;
                profile.name = DEFAULT_PROFILE_NAME.to_string();
            }
        }
    }
    if !seen_default {
        set.profiles.insert(
            0,
            ModelProfile {
                id: DEFAULT_PROFILE_ID.to_string(),
                name: DEFAULT_PROFILE_NAME.to_string(),
                is_default: true,
                config: ServerConfig {
                    model_path: model_path.to_string_lossy().to_string(),
                    ..Default::default()
                },
            },
        );
    }
    if !set.profiles.iter().any(|p| p.id == set.active_id) {
        set.active_id = set
            .profiles
            .iter()
            .find(|p| p.is_default)
            .map(|p| p.id.clone())
            .unwrap_or_else(|| DEFAULT_PROFILE_ID.to_string());
    }
    for profile in &mut set.profiles {
        profile.config.model_path = model_path.to_string_lossy().to_string();
    }
}

fn seeded_profiles(cfg: ServerConfig) -> ModelProfiles {
    ModelProfiles {
        active_id: DEFAULT_PROFILE_ID.to_string(),
        profiles: vec![ModelProfile {
            id: DEFAULT_PROFILE_ID.to_string(),
            name: DEFAULT_PROFILE_NAME.to_string(),
            is_default: true,
            config: cfg,
        }],
    }
}

fn backup_corrupt_primary(primary: &Path) {
    let backup = PathBuf::from(format!("{}.bak", primary.to_string_lossy()));
    if backup.exists() {
        return;
    }
    if let Ok(raw) = fs::read_to_string(primary)
        && (serde_json::from_str::<ModelProfiles>(&raw).is_ok()
            || serde_json::from_str::<ServerConfig>(&raw).is_ok())
    {
        return;
    }
    let _ = fs::copy(primary, &backup);
}

pub fn load_model_profiles(app_data_dir: &Path, model_path: &Path) -> ModelProfiles {
    let primary = model_config_path(app_data_dir, model_path);
    let fallback = PathBuf::from(format!("{}.llama.json", model_path.to_string_lossy()));
    let mut corrupt_primary = false;

    if primary.exists() {
        if let Ok(raw) = fs::read_to_string(&primary) {
            if let Ok(mut set) = serde_json::from_str::<ModelProfiles>(&raw) {
                normalize_profiles(&mut set, model_path);
                return set;
            }
            if let Ok(mut cfg) = serde_json::from_str::<ServerConfig>(&raw) {
                cfg.model_path = model_path.to_string_lossy().to_string();
                let set = seeded_profiles(cfg);
                let _ = save_model_profiles(app_data_dir, model_path, &set);
                return set;
            }
        }
        backup_corrupt_primary(&primary);
        corrupt_primary = true;
    }

    if let Ok(raw) = fs::read_to_string(&fallback)
        && let Ok(mut cfg) = serde_json::from_str::<ServerConfig>(&raw)
    {
        cfg.model_path = model_path.to_string_lossy().to_string();
        let set = seeded_profiles(cfg);
        if !corrupt_primary {
            let _ = save_model_profiles(app_data_dir, model_path, &set);
        }
        return set;
    }

    seeded_profiles(ServerConfig {
        model_path: model_path.to_string_lossy().to_string(),
        ..Default::default()
    })
}

pub fn save_model_profiles(
    app_data_dir: &Path,
    model_path: &Path,
    profiles: &ModelProfiles,
) -> Result<(), String> {
    let path = model_config_path(app_data_dir, model_path);
    if path.exists() {
        backup_corrupt_primary(&path);
    }
    let json = serde_json::to_string_pretty(profiles).map_err(|e| e.to_string())?;
    write_atomic(&path, json.as_bytes()).map_err(|e| e.to_string())
}

pub fn validate_profile_name(
    name: &str,
    profiles: &[ModelProfile],
    exclude_id: Option<&str>,
) -> Result<String, String> {
    let normalized = name.trim();
    if normalized.is_empty() {
        return Err("Profile name cannot be empty.".to_string());
    }
    if normalized.chars().any(|c| c.is_control()) {
        return Err("Profile name contains invalid characters.".to_string());
    }
    if normalized.to_lowercase() == DEFAULT_PROFILE_NAME.to_lowercase() {
        return Err("The name Default is reserved for the default profile.".to_string());
    }
    if profiles.iter().any(|p| {
        Some(p.id.as_str()) != exclude_id && p.name.to_lowercase() == normalized.to_lowercase()
    }) {
        return Err("A profile with this name already exists for this model.".to_string());
    }
    Ok(normalized.to_string())
}

fn next_profile_id(profiles: &[ModelProfile]) -> String {
    let mut n = 1;
    loop {
        let id = format!("profile-{n}");
        if !profiles.iter().any(|p| p.id == id) {
            return id;
        }
        n += 1;
    }
}

pub fn create_profile(
    profiles: &mut ModelProfiles,
    name: &str,
    cfg: ServerConfig,
) -> Result<ModelProfile, String> {
    let name = validate_profile_name(name, &profiles.profiles, None)?;
    let profile = ModelProfile {
        id: next_profile_id(&profiles.profiles),
        name,
        is_default: false,
        config: cfg,
    };
    profiles.active_id = profile.id.clone();
    profiles.profiles.push(profile.clone());
    Ok(profile)
}

pub fn rename_profile(profiles: &mut ModelProfiles, id: &str, name: &str) -> Result<(), String> {
    let Some(pos) = profiles.profiles.iter().position(|p| p.id == id) else {
        return Err("Profile not found.".to_string());
    };
    if profiles.profiles[pos].is_default {
        return Err("The default profile cannot be renamed.".to_string());
    }
    let name = validate_profile_name(name, &profiles.profiles, Some(id))?;
    profiles.profiles[pos].name = name;
    Ok(())
}

pub fn delete_profile(profiles: &mut ModelProfiles, id: &str) -> Result<bool, String> {
    let Some(pos) = profiles.profiles.iter().position(|p| p.id == id) else {
        return Err("Profile not found.".to_string());
    };
    if profiles.profiles[pos].is_default {
        return Err("The default profile cannot be deleted.".to_string());
    }
    let was_active = profiles.active_id == id;
    profiles.profiles.remove(pos);
    if was_active {
        profiles.active_id = profiles
            .profiles
            .iter()
            .find(|p| p.is_default)
            .map(|p| p.id.clone())
            .unwrap_or_else(|| DEFAULT_PROFILE_ID.to_string());
    }
    Ok(was_active)
}

pub fn set_active_profile(profiles: &mut ModelProfiles, id: &str) -> Result<(), String> {
    if profiles.profiles.iter().any(|p| p.id == id) {
        profiles.active_id = id.to_string();
        Ok(())
    } else {
        Err("Profile not found.".to_string())
    }
}

#[cfg(test)]
pub fn save_model_config(
    app_data_dir: &Path,
    model_path: &Path,
    cfg: &ServerConfig,
) -> Result<(), String> {
    let mut set = load_model_profiles(app_data_dir, model_path);
    set.set_active_config(cfg);
    save_model_profiles(app_data_dir, model_path, &set)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::server_mgr::LoraAdapterConfig;

    fn profiles_test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "llama-manager-profiles-test-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn legacy_bare_config_seeds_default_profile() {
        let dir = profiles_test_dir("legacy");
        let cfg = ServerConfig {
            model_path: "models/legacy.gguf".into(),
            context_size: 16384,
            port: 18099,
            ..Default::default()
        };
        let primary = model_config_path(&dir, Path::new(&cfg.model_path));
        std::fs::write(&primary, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

        let set = load_model_profiles(&dir, Path::new(&cfg.model_path));

        assert_eq!(set.profiles.len(), 1);
        assert_eq!(set.profiles[0].id, DEFAULT_PROFILE_ID);
        assert_eq!(set.profiles[0].name, DEFAULT_PROFILE_NAME);
        assert!(set.profiles[0].is_default);
        assert_eq!(set.active_id, DEFAULT_PROFILE_ID);
        assert_eq!(set.profiles[0].config.context_size, 16384);
        assert_eq!(set.profiles[0].config.port, 18099);
        let raw = std::fs::read_to_string(&primary).unwrap();
        assert!(raw.contains("profiles"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sidecar_seeds_default_when_no_central_config() {
        let dir = profiles_test_dir("sidecar");
        let model_path = dir.join("sidecar.gguf");
        let cfg = ServerConfig {
            model_path: model_path.to_string_lossy().to_string(),
            context_size: 8192,
            port: 18101,
            ..Default::default()
        };
        let sidecar = PathBuf::from(format!("{}.llama.json", cfg.model_path));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&sidecar, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

        let set = load_model_profiles(&dir, &model_path);

        assert_eq!(set.profiles.len(), 1);
        assert_eq!(set.profiles[0].config.context_size, 8192);
        assert_eq!(set.profiles[0].config.port, 18101);
        assert!(model_config_path(&dir, &model_path).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_files_seed_factory_default_without_writing() {
        let dir = profiles_test_dir("missing");
        let model_path = dir.join("fresh.gguf");

        let set = load_model_profiles(&dir, &model_path);

        assert_eq!(set.profiles.len(), 1);
        assert!(set.profiles[0].is_default);
        assert_eq!(set.profiles[0].config.context_size, 4096);
        assert_eq!(set.profiles[0].config.port, 8080);
        assert!(!model_config_path(&dir, &model_path).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_primary_falls_back_and_backs_up_before_overwrite() {
        let dir = profiles_test_dir("corrupt");
        let model_path = dir.join("broken.gguf");
        let primary = model_config_path(&dir, &model_path);
        std::fs::write(&primary, "{not json").unwrap();

        let set = load_model_profiles(&dir, &model_path);
        assert_eq!(set.profiles.len(), 1);
        assert_eq!(set.profiles[0].config.context_size, 4096);

        save_model_profiles(&dir, &model_path, &set).unwrap();
        let backup = PathBuf::from(format!("{}.bak", primary.to_string_lossy()));
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), "{not json");
        let reloaded = load_model_profiles(&dir, &model_path);
        assert_eq!(reloaded.profiles.len(), 1);
        assert!(reloaded.profiles[0].is_default);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_primary_does_not_overwrite_existing_backup() {
        let dir = profiles_test_dir("corrupt-existing-bak");
        let model_path = dir.join("broken-bak.gguf");
        let primary = model_config_path(&dir, &model_path);
        let backup = PathBuf::from(format!("{}.bak", primary.to_string_lossy()));
        std::fs::write(&backup, "original-backup").unwrap();
        std::fs::write(&primary, "{new corruption").unwrap();

        let set = load_model_profiles(&dir, &model_path);
        assert_eq!(set.profiles.len(), 1);
        assert!(set.profiles[0].is_default);
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), "original-backup");

        save_model_profiles(&dir, &model_path, &set).unwrap();
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), "original-backup");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn normalization_fixes_missing_and_duplicate_default_active_id_and_model_path() {
        let dir = profiles_test_dir("normalize");
        let model_path = dir.join("normalized.gguf");
        let primary = model_config_path(&dir, &model_path);

        let missing_default = ModelProfiles {
            active_id: "missing-id".into(),
            profiles: vec![ModelProfile {
                id: "profile-1".into(),
                name: "Custom".into(),
                is_default: false,
                config: ServerConfig {
                    model_path: "old/location.gguf".into(),
                    ..Default::default()
                },
            }],
        };
        std::fs::write(
            &primary,
            serde_json::to_string_pretty(&missing_default).unwrap(),
        )
        .unwrap();

        let loaded = load_model_profiles(&dir, &model_path);
        assert_eq!(loaded.profiles.len(), 2);
        assert!(loaded.profiles[0].is_default);
        assert_eq!(loaded.profiles[0].id, DEFAULT_PROFILE_ID);
        assert_eq!(loaded.profiles[0].name, DEFAULT_PROFILE_NAME);
        assert_eq!(loaded.active_id, DEFAULT_PROFILE_ID);
        for profile in &loaded.profiles {
            assert_eq!(profile.config.model_path, model_path.to_string_lossy());
        }

        let dup_default = ModelProfiles {
            active_id: "p2".into(),
            profiles: vec![
                ModelProfile {
                    id: "p1".into(),
                    name: "Renamed Default".into(),
                    is_default: true,
                    config: ServerConfig {
                        model_path: "a.gguf".into(),
                        ..Default::default()
                    },
                },
                ModelProfile {
                    id: "p2".into(),
                    name: "Second".into(),
                    is_default: true,
                    config: ServerConfig {
                        model_path: "b.gguf".into(),
                        ..Default::default()
                    },
                },
            ],
        };
        std::fs::write(
            &primary,
            serde_json::to_string_pretty(&dup_default).unwrap(),
        )
        .unwrap();

        let loaded = load_model_profiles(&dir, &model_path);
        assert_eq!(loaded.profiles.iter().filter(|p| p.is_default).count(), 1);
        assert!(loaded.profiles[0].is_default);
        assert_eq!(loaded.profiles[0].name, DEFAULT_PROFILE_NAME);
        assert!(!loaded.profiles[1].is_default);
        assert_eq!(loaded.active_id, "p2");
        for profile in &loaded.profiles {
            assert_eq!(profile.config.model_path, model_path.to_string_lossy());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn profile_names_are_validated() {
        let dir = profiles_test_dir("names");
        let model_path = dir.join("names.gguf");
        let mut set = load_model_profiles(&dir, &model_path);
        assert_eq!(
            validate_profile_name("  Fast setup  ", &set.profiles, None).unwrap(),
            "Fast setup"
        );
        assert!(validate_profile_name("เร็ว", &set.profiles, None).is_ok());
        assert!(validate_profile_name("", &set.profiles, None).is_err());
        assert!(validate_profile_name("   ", &set.profiles, None).is_err());
        assert!(validate_profile_name("default", &set.profiles, None).is_err());
        assert!(validate_profile_name("DEFAULT", &set.profiles, None).is_err());
        let bad = format!("bad{}name", char::from(10u8));
        assert!(validate_profile_name(&bad, &set.profiles, None).is_err());
        create_profile(&mut set, "Fast", ServerConfig::default()).unwrap();
        assert!(validate_profile_name("fast", &set.profiles, None).is_err());
        create_profile(&mut set, "Été", ServerConfig::default()).unwrap();
        assert!(validate_profile_name("été", &set.profiles, None).is_err());
        assert!(validate_profile_name("FAST", &set.profiles, Some(DEFAULT_PROFILE_ID)).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn create_profile_activates_and_preserves_snapshots() {
        let dir = profiles_test_dir("create");
        let model_path = dir.join("create.gguf");
        let mut set = load_model_profiles(&dir, &model_path);
        let cfg = ServerConfig {
            model_path: model_path.to_string_lossy().to_string(),
            context_size: 32768,
            temperature: 0.2,
            lora_adapters: vec![LoraAdapterConfig {
                path: "adapter.gguf".into(),
                scale: 0.5,
                enabled: true,
            }],
            ..Default::default()
        };

        let created = create_profile(&mut set, "Long context", cfg.clone()).unwrap();

        assert_ne!(created.id, DEFAULT_PROFILE_ID);
        assert_eq!(set.active_id, created.id);
        assert_eq!(set.profiles.len(), 2);
        assert_eq!(set.active_config(), cfg);
        assert_eq!(set.profiles[0].config.context_size, 4096);
        assert!(create_profile(&mut set, "long context", cfg.clone()).is_err());
        assert!(create_profile(&mut set, "Default", cfg).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rename_and_delete_profile_lifecycle() {
        let dir = profiles_test_dir("lifecycle");
        let model_path = dir.join("lifecycle.gguf");
        let mut set = load_model_profiles(&dir, &model_path);
        let created = create_profile(&mut set, "Fast", ServerConfig::default()).unwrap();

        rename_profile(&mut set, &created.id, "Everyday").unwrap();
        let renamed = set.profiles.iter().find(|p| p.id == created.id).unwrap();
        assert_eq!(renamed.name, "Everyday");
        assert_eq!(set.active_id, created.id);
        assert!(rename_profile(&mut set, DEFAULT_PROFILE_ID, "Mine").is_err());

        set_active_profile(&mut set, DEFAULT_PROFILE_ID).unwrap();
        assert_eq!(set.active_id, DEFAULT_PROFILE_ID);
        assert!(set_active_profile(&mut set, "missing").is_err());
        set_active_profile(&mut set, &created.id).unwrap();

        assert!(delete_profile(&mut set, &created.id).unwrap());
        assert_eq!(set.profiles.len(), 1);
        assert_eq!(set.active_id, DEFAULT_PROFILE_ID);
        assert!(delete_profile(&mut set, DEFAULT_PROFILE_ID).is_err());
        assert!(delete_profile(&mut set, "missing").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_model_config_updates_only_active_profile() {
        let dir = profiles_test_dir("saveactive");
        let model_path = Path::new("models/shared.gguf");
        let mut set = load_model_profiles(&dir, model_path);
        let alt = ServerConfig {
            model_path: model_path.to_string_lossy().to_string(),
            context_size: 8192,
            ..Default::default()
        };
        create_profile(&mut set, "Alt", alt).unwrap();
        save_model_profiles(&dir, model_path, &set).unwrap();

        let modified = ServerConfig {
            context_size: 16384,
            ..set.active_config()
        };
        save_model_config(&dir, model_path, &modified).unwrap();

        let reloaded = load_model_profiles(&dir, model_path);
        assert_eq!(reloaded.active_id, set.active_id);
        let alt = reloaded.profiles.iter().find(|p| p.name == "Alt").unwrap();
        assert_eq!(alt.config.context_size, 16384);
        let default = reloaded.profiles.iter().find(|p| p.is_default).unwrap();
        assert_eq!(default.config.context_size, 4096);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn same_filename_different_directory_shares_profiles() {
        let dir = profiles_test_dir("shared");
        let path_a = dir.join("a").join("model.gguf");
        let path_b = dir.join("b").join("model.gguf");
        let mut set = load_model_profiles(&dir, &path_a);
        let cfg = ServerConfig {
            model_path: path_a.to_string_lossy().to_string(),
            context_size: 2222,
            ..Default::default()
        };
        create_profile(&mut set, "Shared", cfg).unwrap();
        save_model_profiles(&dir, &path_a, &set).unwrap();

        let reloaded = load_model_profiles(&dir, &path_b);
        assert!(reloaded.profiles.iter().any(|p| p.name == "Shared"));
        assert_eq!(reloaded.active_config().context_size, 2222);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn central_config_wins_over_sidecar_when_both_exist() {
        let dir = profiles_test_dir("precedence");
        let model_path = dir.join("both.gguf");
        let central = ServerConfig {
            model_path: model_path.to_string_lossy().to_string(),
            context_size: 1111,
            ..Default::default()
        };
        let sidecar_cfg = ServerConfig {
            model_path: model_path.to_string_lossy().to_string(),
            context_size: 2222,
            ..Default::default()
        };
        let primary = model_config_path(&dir, &model_path);
        std::fs::write(&primary, serde_json::to_string_pretty(&central).unwrap()).unwrap();
        let sidecar = PathBuf::from(format!("{}.llama.json", central.model_path));
        std::fs::write(
            &sidecar,
            serde_json::to_string_pretty(&sidecar_cfg).unwrap(),
        )
        .unwrap();

        let set = load_model_profiles(&dir, &model_path);

        assert_eq!(set.profiles[0].config.context_size, 1111);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
