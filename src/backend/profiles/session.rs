use std::path::{Path, PathBuf};

use super::store::{
    ModelProfile, ModelProfiles, create_profile, delete_profile, load_model_profiles,
    rename_profile, save_model_profiles, set_active_profile,
};
use crate::backend::server_mgr::{GPU_LAYERS_MAX, ServerConfig};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NormalizeOptions {
    pub models_dir: String,
    pub cores: usize,
    pub max_threads: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileSessionError {
    Validation(String),
    Save(String),
    NotLoaded,
    NoModel,
}

impl std::fmt::Display for ProfileSessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProfileSessionError::Validation(message) | ProfileSessionError::Save(message) => {
                f.write_str(message)
            }
            ProfileSessionError::NotLoaded => f.write_str("No profile loaded."),
            ProfileSessionError::NoModel => f.write_str("No model selected."),
        }
    }
}

pub struct ProfileSession {
    app_data_dir: PathBuf,
    model_path: Option<String>,
    profiles: Option<ModelProfiles>,
    baseline: Option<ServerConfig>,
    generation: u64,
}

impl ProfileSession {
    pub fn new(app_data_dir: PathBuf) -> Self {
        Self {
            app_data_dir,
            model_path: None,
            profiles: None,
            baseline: None,
            generation: 0,
        }
    }

    pub fn model_path(&self) -> Option<&str> {
        self.model_path.as_deref()
    }

    pub fn profiles(&self) -> Option<&ModelProfiles> {
        self.profiles.as_ref()
    }

    pub fn baseline(&self) -> Option<&ServerConfig> {
        self.baseline.as_ref()
    }

    pub fn select_path(&mut self, path: Option<String>) {
        self.model_path = path;
        self.baseline = None;
    }

    pub fn clear(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.model_path = None;
        self.profiles = None;
        self.baseline = None;
    }

    pub fn begin_load(&mut self, model_path: &str) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.model_path = Some(model_path.to_string());
        self.baseline = None;
        self.profiles = Some(load_model_profiles(
            &self.app_data_dir,
            Path::new(model_path),
        ));
        self.generation
    }

    pub fn complete_load(
        &mut self,
        token: u64,
        model_path: &str,
        profiles: ModelProfiles,
        config: &ServerConfig,
        options: &NormalizeOptions,
    ) -> Option<ServerConfig> {
        if token != self.generation {
            return None;
        }
        let normalized = normalize_for_form(config.clone(), model_path, options);
        self.model_path = Some(model_path.to_string());
        self.profiles = Some(profiles);
        self.baseline = Some(normalized.clone());
        Some(normalized)
    }

    pub fn is_dirty(&self, current: &ServerConfig) -> bool {
        self.baseline
            .as_ref()
            .is_some_and(|baseline| baseline != current)
    }

    pub fn reset_config(&self) -> Option<ServerConfig> {
        self.baseline.clone()
    }

    pub fn save(&mut self, config: &ServerConfig) -> Result<(), ProfileSessionError> {
        let model_path = if config.model_path.trim().is_empty() {
            self.model_path
                .clone()
                .ok_or(ProfileSessionError::NoModel)?
        } else {
            config.model_path.clone()
        };
        let mut set = match &self.profiles {
            Some(set) if self.model_path.as_deref() == Some(model_path.as_str()) => set.clone(),
            _ => load_model_profiles(&self.app_data_dir, Path::new(&model_path)),
        };
        set.set_active_config(config);
        save_model_profiles(&self.app_data_dir, Path::new(&model_path), &set)
            .map_err(ProfileSessionError::Save)?;
        self.model_path = Some(model_path);
        self.profiles = Some(set);
        self.baseline = Some(config.clone());
        Ok(())
    }

    pub fn switch_profile(
        &mut self,
        id: &str,
        options: &NormalizeOptions,
    ) -> Result<Option<ServerConfig>, ProfileSessionError> {
        let Some(current) = self.profiles.clone() else {
            return Ok(None);
        };
        if current.active_id == id {
            return Ok(None);
        }
        let model_path = self
            .model_path
            .clone()
            .ok_or(ProfileSessionError::NoModel)?;
        let mut set = current;
        set_active_profile(&mut set, id).map_err(ProfileSessionError::Validation)?;
        save_model_profiles(&self.app_data_dir, Path::new(&model_path), &set)
            .map_err(ProfileSessionError::Save)?;
        let config = normalize_for_form(set.active_config(), &model_path, options);
        self.profiles = Some(set);
        self.baseline = Some(config.clone());
        Ok(Some(config))
    }

    pub fn create_profile(
        &mut self,
        name: &str,
        config: &ServerConfig,
    ) -> Result<ModelProfile, ProfileSessionError> {
        let mut set = self
            .profiles
            .clone()
            .ok_or(ProfileSessionError::NotLoaded)?;
        let model_path = self
            .model_path
            .clone()
            .filter(|path| !path.is_empty())
            .or_else(|| (!config.model_path.trim().is_empty()).then(|| config.model_path.clone()))
            .ok_or(ProfileSessionError::NoModel)?;
        let created = create_profile(&mut set, name, config.clone())
            .map_err(ProfileSessionError::Validation)?;
        save_model_profiles(&self.app_data_dir, Path::new(&model_path), &set)
            .map_err(ProfileSessionError::Save)?;
        self.model_path = Some(model_path);
        self.profiles = Some(set);
        self.baseline = Some(config.clone());
        Ok(created)
    }

    pub fn rename_profile(&mut self, id: &str, name: &str) -> Result<(), ProfileSessionError> {
        let mut set = self
            .profiles
            .clone()
            .ok_or(ProfileSessionError::NotLoaded)?;
        let model_path = self
            .model_path
            .clone()
            .ok_or(ProfileSessionError::NoModel)?;
        rename_profile(&mut set, id, name).map_err(ProfileSessionError::Validation)?;
        save_model_profiles(&self.app_data_dir, Path::new(&model_path), &set)
            .map_err(ProfileSessionError::Save)?;
        self.profiles = Some(set);
        Ok(())
    }

    pub fn delete_profile(
        &mut self,
        id: &str,
        options: &NormalizeOptions,
    ) -> Result<Option<ServerConfig>, ProfileSessionError> {
        let Some(current) = self.profiles.clone() else {
            return Ok(None);
        };
        let model_path = self
            .model_path
            .clone()
            .ok_or(ProfileSessionError::NoModel)?;
        let mut set = current;
        let was_active = delete_profile(&mut set, id).map_err(ProfileSessionError::Validation)?;
        save_model_profiles(&self.app_data_dir, Path::new(&model_path), &set)
            .map_err(ProfileSessionError::Save)?;
        self.profiles = Some(set);
        if was_active {
            let set = self.profiles.as_ref().expect("profiles saved above");
            let config = normalize_for_form(set.active_config(), &model_path, options);
            self.baseline = Some(config.clone());
            Ok(Some(config))
        } else {
            Ok(None)
        }
    }
}

fn parse_rounded(text: String, fallback: f64) -> f64 {
    text.parse().unwrap_or(fallback)
}

pub fn normalize_for_form(
    mut config: ServerConfig,
    model_path: &str,
    options: &NormalizeOptions,
) -> ServerConfig {
    config.model_path = model_path.to_string();
    config.models_dir = options.models_dir.clone();
    config.execution_mode = match config.execution_mode.as_str() {
        "cpu" => "cpu",
        "custom" => "custom",
        _ => "gpu",
    }
    .to_string();
    config.gpu_layers = config.gpu_layers.clamp(0, GPU_LAYERS_MAX);
    let threads_max = options.max_threads.max(1);
    let threads = if config.threads > 0 {
        config.threads as usize
    } else {
        options.cores.max(1)
    }
    .min(threads_max);
    config.threads = threads as i32;
    config.temperature = parse_rounded(format!("{:.2}", config.temperature), 0.7);
    config.top_p = parse_rounded(format!("{:.2}", config.top_p), 0.9);
    config.min_p = parse_rounded(format!("{:.2}", config.min_p), 0.05);
    config.typical_p = parse_rounded(format!("{:.2}", config.typical_p), 1.0);
    config.repeat_penalty = parse_rounded(format!("{:.2}", config.repeat_penalty), 1.1);
    config.presence_penalty = parse_rounded(format!("{:.2}", config.presence_penalty), 0.0);
    config.frequency_penalty = parse_rounded(format!("{:.2}", config.frequency_penalty), 0.0);
    config.rope_scale = parse_rounded(format!("{:.2}", config.rope_scale), 1.0);
    config.rope_freq_base = parse_rounded(format!("{:.0}", config.rope_freq_base), 0.0);
    config.cache_type_k = match config.cache_type_k.as_str() {
        "q8_0" => "q8_0",
        "q4_0" => "q4_0",
        _ => "f16",
    }
    .to_string();
    config.cache_type_v = match config.cache_type_v.as_str() {
        "q8_0" => "q8_0",
        "q4_0" => "q4_0",
        _ => "f16",
    }
    .to_string();
    config.split_mode = match config.split_mode.as_str() {
        "layer" => "layer",
        "row" => "row",
        _ => "none",
    }
    .to_string();
    config.rope_scaling = match config.rope_scaling.as_str() {
        "linear" => "linear",
        "yarn" => "yarn",
        _ => "none",
    }
    .to_string();
    config.reasoning_format = match config.reasoning_format.as_str() {
        "deepseek-legacy" => "deepseek-legacy",
        "deepseek" => "deepseek",
        _ => "none",
    }
    .to_string();
    config.reasoning_effort = match config.reasoning_effort.as_str() {
        "off" => "off",
        "low" => "low",
        "medium" => "medium",
        "high" => "high",
        "max" => "max",
        _ => "auto",
    }
    .to_string();
    config.metrics = true;
    config
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::profiles::store::model_config_path;
    use std::fs;

    fn session_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "llama-manager-session-test-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn options() -> NormalizeOptions {
        NormalizeOptions {
            models_dir: "models".into(),
            cores: 8,
            max_threads: 16,
        }
    }

    fn cfg(path: &str) -> ServerConfig {
        ServerConfig {
            model_path: path.into(),
            host: "127.0.0.1".into(),
            port: 8080,
            context_size: 4096,
            ..Default::default()
        }
    }

    fn seed_session(dir: &Path, model_path: &str) -> ProfileSession {
        let mut set = load_model_profiles(dir, Path::new(model_path));
        set.active_id = super::super::store::DEFAULT_PROFILE_ID.into();
        let mut alt = cfg(model_path);
        alt.context_size = 8192;
        let created = create_profile(&mut set, "Alt", alt).unwrap();
        set.active_id = super::super::store::DEFAULT_PROFILE_ID.into();
        save_model_profiles(dir, Path::new(model_path), &set).unwrap();
        assert!(!created.id.is_empty());
        ProfileSession::new(dir.to_path_buf())
    }

    #[test]
    fn stale_generation_completion_is_ignored() {
        let dir = session_dir("generation");
        let model_a = dir.join("a.gguf").to_string_lossy().to_string();
        let model_b = dir.join("b.gguf").to_string_lossy().to_string();
        let mut session = ProfileSession::new(dir.clone());

        let first = session.begin_load(&model_a);
        let second = session.begin_load(&model_b);
        assert!(second > first);
        let set_b = load_model_profiles(&dir, Path::new(&model_b));
        let current = session
            .complete_load(second, &model_b, set_b.clone(), &cfg(&model_b), &options())
            .expect("current token accepted");
        assert_eq!(session.model_path(), Some(model_b.as_str()));
        assert_eq!(session.baseline(), Some(&current));

        let stale_cfg = cfg(&model_a);
        assert!(
            session
                .complete_load(
                    first,
                    &model_a,
                    load_model_profiles(&dir, Path::new(&model_a)),
                    &stale_cfg,
                    &options()
                )
                .is_none()
        );
        assert_eq!(session.model_path(), Some(model_b.as_str()));
        assert_eq!(session.baseline(), Some(&current));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dirty_tracks_normalized_load_edit_reset_and_save() {
        let dir = session_dir("dirty");
        let model_path = dir.join("dirty.gguf").to_string_lossy().to_string();
        let mut session = seed_session(&dir, &model_path);
        let token = session.begin_load(&model_path);
        let raw = ServerConfig {
            model_path: model_path.clone(),
            threads: 0,
            temperature: 0.12345,
            gpu_layers: -5,
            execution_mode: "weird".into(),
            cache_type_k: "bogus".into(),
            metrics: false,
            ..Default::default()
        };
        let loaded = session
            .complete_load(
                token,
                &model_path,
                load_model_profiles(&dir, Path::new(&model_path)),
                &raw,
                &options(),
            )
            .expect("load completes");
        assert_eq!(loaded.threads, 8);
        assert_eq!(loaded.temperature, 0.12);
        assert_eq!(loaded.gpu_layers, 0);
        assert_eq!(loaded.execution_mode, "gpu");
        assert_eq!(loaded.cache_type_k, "f16");
        assert!(loaded.metrics);
        assert_eq!(loaded.models_dir, "models");
        assert!(!session.is_dirty(&loaded));

        let mut edited = loaded.clone();
        edited.context_size = 16384;
        assert!(session.is_dirty(&edited));
        assert_eq!(session.reset_config(), Some(loaded.clone()));
        assert!(!session.is_dirty(&loaded));

        session.save(&edited).unwrap();
        assert!(!session.is_dirty(&edited));
        assert_eq!(session.baseline(), Some(&edited));
        let reloaded = load_model_profiles(&dir, Path::new(&model_path));
        assert_eq!(reloaded.active_config().context_size, 16384);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_error_propagates_without_updating_memory() {
        let dir = session_dir("save-error");
        let model_path = dir.join("broken.gguf").to_string_lossy().to_string();
        let mut session = seed_session(&dir, &model_path);
        let token = session.begin_load(&model_path);
        let loaded = session
            .complete_load(
                token,
                &model_path,
                load_model_profiles(&dir, Path::new(&model_path)),
                &cfg(&model_path),
                &options(),
            )
            .unwrap();
        let mut edited = loaded.clone();
        edited.context_size = 32768;

        let primary = model_config_path(&dir, Path::new(&model_path));
        fs::remove_file(&primary).unwrap();
        fs::create_dir_all(&primary).unwrap();
        assert!(session.save(&edited).is_err());
        assert_eq!(session.baseline(), Some(&loaded));
        assert!(session.profiles().unwrap().active_config().context_size != 32768);
        assert!(session.is_dirty(&edited));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn profile_switch_create_rename_and_delete_keep_pointer_and_baseline_together() {
        let dir = session_dir("profiles");
        let model_path = dir.join("profiles.gguf").to_string_lossy().to_string();
        let mut session = seed_session(&dir, &model_path);
        let token = session.begin_load(&model_path);
        let loaded = session
            .complete_load(
                token,
                &model_path,
                load_model_profiles(&dir, Path::new(&model_path)),
                &cfg(&model_path),
                &options(),
            )
            .unwrap();
        assert_eq!(loaded.context_size, 4096);

        let alt_id = session
            .profiles()
            .unwrap()
            .profiles
            .iter()
            .find(|p| p.name == "Alt")
            .unwrap()
            .id
            .clone();
        let switched = session
            .switch_profile(&alt_id, &options())
            .unwrap()
            .unwrap();
        assert_eq!(session.profiles().unwrap().active_id, alt_id);
        assert_eq!(session.baseline(), Some(&switched));
        assert_eq!(switched.context_size, 8192);
        assert!(!session.is_dirty(&switched));

        let mut new_cfg = switched.clone();
        new_cfg.context_size = 2048;
        let created = session.create_profile("Thrifty", &new_cfg).unwrap();
        assert_eq!(session.profiles().unwrap().active_id, created.id);
        assert_eq!(session.baseline(), Some(&new_cfg));
        assert!(!session.is_dirty(&new_cfg));

        session.rename_profile(&created.id, "Tiny").unwrap();
        assert!(
            session
                .profiles()
                .unwrap()
                .profiles
                .iter()
                .any(|p| p.id == created.id && p.name == "Tiny")
        );
        assert_eq!(session.baseline(), Some(&new_cfg));

        let fallback = session
            .delete_profile(&created.id, &options())
            .unwrap()
            .unwrap();
        let set = session.profiles().unwrap();
        assert_eq!(set.active_id, super::super::store::DEFAULT_PROFILE_ID);
        assert_eq!(session.baseline(), Some(&fallback));
        assert_eq!(fallback.context_size, 4096);
        let disk = load_model_profiles(&dir, Path::new(&model_path));
        assert_eq!(disk.active_id, super::super::store::DEFAULT_PROFILE_ID);
        assert_eq!(disk.profiles.iter().filter(|p| p.name != "Tiny").count(), 2);
        let _ = fs::remove_dir_all(&dir);
    }
}
