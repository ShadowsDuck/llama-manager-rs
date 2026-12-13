use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{
    Arc, Condvar, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

use super::cmd_exec::{hidden_command, listener_pid, port_available, process_name};
#[cfg(windows)]
use super::job_object::JobHandle;
use super::log_store::{InstanceSnapshot, LogSource, LogStore};
use super::release_mgr::server_exe_name;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoraAdapterConfig {
    pub path: String,
    pub scale: f64,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerConfig {
    pub model_path: String,
    #[serde(default)]
    pub execution_mode: String,
    pub host: String,
    pub port: u16,
    pub gpu_layers: i32,
    pub context_size: i32,
    pub threads: i32,
    pub batch_size: i32,
    pub flash_attention: bool,
    pub extra_args: String,

    pub temperature: f64,
    pub top_p: f64,
    pub top_k: i32,
    pub min_p: f64,
    pub typical_p: f64,
    pub repeat_penalty: f64,
    pub repeat_last_n: i32,
    pub presence_penalty: f64,
    pub frequency_penalty: f64,
    pub max_predict: i32,
    pub seed: i32,

    pub micro_batch_size: i32,
    pub cache_type_k: String,
    pub cache_type_v: String,
    pub mlock: bool,
    pub no_mmap: bool,

    pub parallel_slots: i32,
    pub cont_batching: bool,
    pub threads_http: i32,
    pub threads_batch: i32,
    pub embedding: bool,
    pub metrics: bool,

    pub main_gpu: i32,
    #[serde(default)]
    pub device: String,
    pub split_mode: String,
    pub rope_scaling: String,
    pub rope_scale: f64,
    pub rope_freq_base: f64,

    pub router_mode: bool,
    pub models_dir: String,

    pub mmproj_path: String,

    pub draft_model_path: String,
    pub draft_max_tokens: i32,
    pub draft_gpu_layers: i32,
    pub draft_spec_type: String,

    pub reasoning_format: String,
    pub reasoning_effort: String,
    pub enable_jinja: bool,

    #[serde(default)]
    pub lora_adapters: Vec<LoraAdapterConfig>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            model_path: String::new(),
            execution_mode: "gpu".into(),
            host: "127.0.0.1".into(),
            port: 8080,
            gpu_layers: 99,
            context_size: 4096,
            threads: 0,
            batch_size: 512,
            flash_attention: true,
            extra_args: String::new(),
            temperature: 0.7,
            top_p: 0.9,
            top_k: 40,
            min_p: 0.05,
            typical_p: 1.0,
            repeat_penalty: 1.1,
            repeat_last_n: 64,
            presence_penalty: 0.0,
            frequency_penalty: 0.0,
            max_predict: -1,
            seed: -1,
            micro_batch_size: 512,
            cache_type_k: "f16".into(),
            cache_type_v: "f16".into(),
            mlock: false,
            no_mmap: false,
            parallel_slots: 1,
            cont_batching: true,
            threads_http: 0,
            threads_batch: 0,
            embedding: false,
            metrics: false,
            main_gpu: 0,
            device: String::new(),
            split_mode: "none".into(),
            rope_scaling: "none".into(),
            rope_scale: 1.0,
            rope_freq_base: 0.0,
            router_mode: false,
            models_dir: String::new(),
            mmproj_path: String::new(),
            draft_model_path: String::new(),
            draft_max_tokens: 16,
            draft_gpu_layers: 99,
            draft_spec_type: "none".into(),
            reasoning_format: "none".into(),
            reasoning_effort: "auto".into(),
            enable_jinja: false,
            lora_adapters: Vec::new(),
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
    fs::write(path, json).map_err(|e| e.to_string())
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

pub fn save_model_config(
    app_data_dir: &Path,
    model_path: &Path,
    cfg: &ServerConfig,
) -> Result<(), String> {
    let mut set = load_model_profiles(app_data_dir, model_path);
    set.set_active_config(cfg);
    save_model_profiles(app_data_dir, model_path, &set)
}

/// True for bind addresses that listen on all interfaces (LAN-exposed).
pub fn is_lan_bind_host(host: &str) -> bool {
    matches!(host.trim(), "0.0.0.0" | "::" | "*")
}

pub fn build_server_args(cfg: &ServerConfig) -> Vec<String> {
    let mut args = vec![
        "--host".into(),
        cfg.host.clone(),
        "--port".into(),
        cfg.port.to_string(),
        "-c".into(),
        cfg.context_size.to_string(),
        "-b".into(),
        cfg.batch_size.to_string(),
    ];

    let is_cpu_only =
        cfg.execution_mode == "cpu" || (cfg.execution_mode != "gpu" && cfg.gpu_layers == 0);
    if is_cpu_only {
        args.extend(["-ngl".into(), "0".into(), "--device".into(), "none".into()]);
    } else if cfg.execution_mode == "gpu" {
        let ngl = if cfg.gpu_layers <= 0 {
            99
        } else {
            cfg.gpu_layers
        };
        args.extend(["-ngl".into(), ngl.to_string()]);
    } else {
        args.extend(["-ngl".into(), cfg.gpu_layers.max(0).to_string()]);
    }

    if !is_cpu_only && !cfg.device.trim().is_empty() {
        args.extend(["--device".into(), cfg.device.clone()]);
    }

    if cfg.router_mode {
        args.extend(["--models-path".into(), cfg.models_dir.clone()]);
        if !cfg.model_path.is_empty() {
            args.extend(["-m".into(), cfg.model_path.clone()]);
        }
    } else {
        args.extend(["-m".into(), cfg.model_path.clone()]);
    }

    if !cfg.mmproj_path.trim().is_empty() && Path::new(&cfg.mmproj_path).exists() {
        args.extend(["--mmproj".into(), cfg.mmproj_path.clone()]);
        if is_cpu_only {
            args.extend(["--mmproj-device".into(), "none".into()]);
        }
    }

    let mut has_draft = false;
    if !cfg.draft_model_path.trim().is_empty() && Path::new(&cfg.draft_model_path).exists() {
        has_draft = true;
        args.extend(["-md".into(), cfg.draft_model_path.clone()]);
        if is_cpu_only {
            args.extend([
                "--spec-draft-ngl".into(),
                "0".into(),
                "--spec-draft-device".into(),
                "none".into(),
            ]);
        } else if cfg.draft_gpu_layers > 0 {
            args.extend(["--spec-draft-ngl".into(), cfg.draft_gpu_layers.to_string()]);
        }
    }
    if !cfg.draft_spec_type.is_empty() && cfg.draft_spec_type != "none" {
        args.extend(["--spec-type".into(), cfg.draft_spec_type.clone()]);
    }
    if (has_draft || (!cfg.draft_spec_type.is_empty() && cfg.draft_spec_type != "none"))
        && cfg.draft_max_tokens > 0
    {
        args.extend([
            "--spec-draft-n-max".into(),
            cfg.draft_max_tokens.to_string(),
        ]);
    }

    if cfg.threads > 0 {
        args.extend(["-t".into(), cfg.threads.to_string()]);
    }
    args.extend([
        "-fa".into(),
        if cfg.flash_attention { "auto" } else { "off" }.into(),
    ]);

    if cfg.temperature > 0.0 {
        args.extend(["--temp".into(), format!("{:.2}", cfg.temperature)]);
    }
    if cfg.top_p > 0.0 && cfg.top_p <= 1.0 {
        args.extend(["--top-p".into(), format!("{:.2}", cfg.top_p)]);
    }
    if cfg.top_k > 0 {
        args.extend(["--top-k".into(), cfg.top_k.to_string()]);
    }
    if cfg.min_p > 0.0 {
        args.extend(["--min-p".into(), format!("{:.2}", cfg.min_p)]);
    }
    if cfg.typical_p > 0.0 && (cfg.typical_p - 1.0).abs() > f64::EPSILON {
        args.extend(["--typical".into(), format!("{:.2}", cfg.typical_p)]);
    }
    if cfg.repeat_penalty > 0.0 {
        args.extend([
            "--repeat-penalty".into(),
            format!("{:.2}", cfg.repeat_penalty),
        ]);
    }
    if cfg.repeat_last_n > 0 {
        args.extend(["--repeat-last-n".into(), cfg.repeat_last_n.to_string()]);
    }
    if cfg.presence_penalty != 0.0 {
        args.extend([
            "--presence-penalty".into(),
            format!("{:.2}", cfg.presence_penalty),
        ]);
    }
    if cfg.frequency_penalty != 0.0 {
        args.extend([
            "--frequency-penalty".into(),
            format!("{:.2}", cfg.frequency_penalty),
        ]);
    }
    if cfg.max_predict > 0 {
        args.extend(["-n".into(), cfg.max_predict.to_string()]);
    } else {
        args.extend(["-n".into(), "-1".into()]);
    }
    if cfg.seed >= 0 {
        args.extend(["--seed".into(), cfg.seed.to_string()]);
    }

    if cfg.micro_batch_size > 0 {
        args.extend(["-ub".into(), cfg.micro_batch_size.to_string()]);
    }
    if !cfg.cache_type_k.is_empty() && cfg.cache_type_k != "f16" {
        args.extend(["--cache-type-k".into(), cfg.cache_type_k.clone()]);
    }
    if !cfg.cache_type_v.is_empty() && cfg.cache_type_v != "f16" {
        args.extend(["--cache-type-v".into(), cfg.cache_type_v.clone()]);
    }
    if cfg.mlock {
        args.push("--mlock".into());
    }
    if cfg.no_mmap {
        args.push("--no-mmap".into());
    }

    if cfg.parallel_slots > 1 {
        args.extend(["-np".into(), cfg.parallel_slots.to_string()]);
    }
    if cfg.cont_batching {
        args.push("-cb".into());
    }
    if cfg.threads_http > 0 {
        args.extend(["--threads-http".into(), cfg.threads_http.to_string()]);
    }
    if cfg.threads_batch > 0 {
        args.extend(["-tb".into(), cfg.threads_batch.to_string()]);
    }
    if cfg.embedding {
        args.push("--embedding".into());
    }
    if cfg.metrics {
        args.push("--metrics".into());
    }

    if cfg.main_gpu > 0 {
        args.extend(["--main-gpu".into(), cfg.main_gpu.to_string()]);
    }
    if !cfg.split_mode.is_empty() && cfg.split_mode != "none" {
        args.extend(["--split-mode".into(), cfg.split_mode.clone()]);
    }
    if !cfg.rope_scaling.is_empty() && cfg.rope_scaling != "none" {
        args.extend(["--rope-scaling".into(), cfg.rope_scaling.clone()]);
    }
    if cfg.rope_scale > 0.0 && (cfg.rope_scale - 1.0).abs() > f64::EPSILON {
        args.extend(["--rope-scale".into(), format!("{:.4}", cfg.rope_scale)]);
    }
    if cfg.rope_freq_base > 0.0 {
        args.extend([
            "--rope-freq-base".into(),
            format!("{:.2}", cfg.rope_freq_base),
        ]);
    }

    if !cfg.extra_args.trim().is_empty() {
        args.extend(cfg.extra_args.split_whitespace().map(str::to_string));
    }

    let lora_paths: Vec<String> = cfg
        .lora_adapters
        .iter()
        .filter(|l| l.enabled && !l.path.trim().is_empty() && Path::new(&l.path).exists())
        .map(|l| l.path.clone())
        .collect();
    if !lora_paths.is_empty() {
        args.extend(["--lora".into(), lora_paths.join(",")]);
    }

    if cfg.enable_jinja {
        args.push("--jinja".into());
    }
    if !cfg.reasoning_format.is_empty() && cfg.reasoning_format != "none" {
        args.extend(["--reasoning-format".into(), cfg.reasoning_format.clone()]);
    }
    if cfg.reasoning_effort == "off" {
        // Verified with `llama-server --help`: `-rea, --reasoning [on|off|auto]`
        // disables thinking at the chat-template level. `auto`/`default` emit no flag.
        args.extend(["--reasoning".into(), "off".into()]);
    } else if !cfg.reasoning_effort.is_empty()
        && cfg.reasoning_effort != "default"
        && cfg.reasoning_effort != "auto"
    {
        args.extend(["--reasoning-effort".into(), cfg.reasoning_effort.clone()]);
    }

    args
}

/// Builds an actionable message when the configured port is already taken.
fn port_conflict_message(port: u16) -> String {
    match listener_pid(port) {
        Some(pid) => {
            let name = process_name(pid).unwrap_or_else(|| "another process".to_string());
            format!(
                "Port {port} is already in use by {name} (PID {pid}). If this is a leftover \
                 llama-server from an earlier session, close it manually or pick a different port."
            )
        }
        None => format!(
            "Port {port} is already in use by another process. Close it or pick a different port."
        ),
    }
}

fn flag_token_name(token: &str) -> &str {
    token.split('=').next().unwrap_or(token)
}

fn is_flag_token(token: &str) -> bool {
    let Some(rest) = token.strip_prefix('-') else {
        return false;
    };
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
}

fn supported_flags_from_help(help: &str) -> HashSet<String> {
    let mut supported = HashSet::new();
    for raw in help.split_whitespace() {
        let token =
            raw.trim_matches(|c: char| matches!(c, '(' | ')' | ',' | ';' | ':' | '[' | ']'));
        let name = flag_token_name(token);
        if is_flag_token(name) {
            supported.insert(name.to_string());
        }
    }
    supported
}

fn filter_args_by_help(args: &[String], help: &str) -> (Vec<String>, Vec<String>) {
    const ESSENTIAL: &[&str] = &["-m", "--model", "--models-path", "--host", "--port"];
    const BOOLEAN: &[&str] = &[
        "--mlock",
        "--no-mmap",
        "-cb",
        "--embedding",
        "--metrics",
        "--jinja",
    ];

    let supported = supported_flags_from_help(help);
    let mut kept: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mut iter = args.iter().peekable();
    while let Some(arg) = iter.next() {
        if !is_flag_token(arg) {
            kept.push(arg.clone());
            continue;
        }
        let name = flag_token_name(arg);
        if supported.is_empty() || ESSENTIAL.contains(&name) || supported.contains(name) {
            kept.push(arg.clone());
            continue;
        }
        skipped.push(name.to_string());
        if arg.contains('=') || BOOLEAN.contains(&name) {
            continue;
        }
        if matches!(iter.peek(), Some(next) if !is_flag_token(next)) {
            let _ = iter.next();
        }
    }
    (kept, skipped)
}

fn fetch_server_help(exe: &Path) -> String {
    match hidden_command(&exe.to_string_lossy())
        .arg("--help")
        .output()
    {
        Ok(out) => {
            let mut help = String::from_utf8_lossy(&out.stdout).into_owned();
            help.push_str(&String::from_utf8_lossy(&out.stderr));
            help
        }
        Err(_) => String::new(),
    }
}

/// A spawned llama-server plus everything needed to tear it down safely.
struct RunningChild {
    child: Child,
    /// Directory the executable was launched from, so callers can tell which
    /// installed backend is currently in use (even after `active_version` is
    /// cleared) before touching its files.
    bin_dir: PathBuf,
    pid: u32,
    #[cfg(windows)]
    job: Option<JobHandle>,
}

impl RunningChild {
    /// Hard-kills the child (and its job object contents on Windows).
    fn force_terminate(&mut self) {
        #[cfg(windows)]
        {
            if let Some(job) = self.job.take() {
                job.terminate();
                let _ = self.child.wait();
                return;
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Requests a graceful stop, then falls back to a hard kill after `timeout`.
    #[cfg(unix)]
    fn graceful_stop(&mut self, timeout: Duration) {
        // The child is spawned with `process_group(0)`, so its pid is also the
        // process-group id; signal the whole group.
        unsafe {
            libc::kill(-(self.pid as i32), libc::SIGTERM);
        }

        let deadline = Instant::now() + timeout;
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                _ => break,
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    #[cfg(not(unix))]
    fn graceful_stop(&mut self, _timeout: Duration) {
        // A hidden console process on Windows has no usable graceful shutdown
        // path (no window to close, no console for CTRL_BREAK), so terminate now.
        self.force_terminate();
    }
}

fn spawn_log_reader<R: std::io::Read + Send + 'static>(
    stream: R,
    log_store: Arc<Mutex<LogStore>>,
    log_source: LogSource,
) {
    std::thread::spawn(move || {
        let reader = BufReader::new(stream);
        for line in reader.lines().map_while(Result::ok) {
            if let Ok(mut store) = log_store.lock() {
                store.append(log_source.clone(), line);
            }
        }
    });
}

pub struct ServerRuntime {
    child: Mutex<Option<RunningChild>>,
    pub running: Arc<AtomicBool>,
    log_store: Arc<Mutex<LogStore>>,
    log_source: LogSource,
    pub polling: AtomicBool,
    poller_wake: (Mutex<()>, Condvar),
    pub started_at: Mutex<Option<Instant>>,
}

impl ServerRuntime {
    pub fn new(log_store: Arc<Mutex<LogStore>>, snapshot: InstanceSnapshot) -> Self {
        Self {
            child: Mutex::new(None),
            running: Arc::new(AtomicBool::new(false)),
            log_source: LogSource::Server(snapshot),
            log_store,
            polling: AtomicBool::new(false),
            poller_wake: (Mutex::new(()), Condvar::new()),
            started_at: Mutex::new(None),
        }
    }

    pub fn append_log(&self, line: String) {
        if let Ok(mut store) = self.log_store.lock() {
            store.append(LogSource::App, line);
        }
    }

    pub fn wait_for_tick(&self, timeout: Duration) {
        if let Ok(guard) = self.poller_wake.0.lock() {
            let _ = self.poller_wake.1.wait_timeout(guard, timeout);
        }
    }

    pub fn start(&self, bin_dir: &Path, cfg: &ServerConfig) -> Result<(), String> {
        self.stop();

        let exe = bin_dir.join(server_exe_name());
        if !exe.exists() {
            return Err(format!(
                "{} not found in {}. Install a backend in Releases first.",
                server_exe_name(),
                bin_dir.display()
            ));
        }

        if !cfg.router_mode {
            if cfg.model_path.trim().is_empty() {
                return Err("No model file selected".into());
            }
            let meta = fs::metadata(&cfg.model_path)
                .map_err(|_| format!("Selected model file does not exist: {}", cfg.model_path))?;
            if meta.len() < 1024 * 1024 {
                return Err(format!("Invalid or empty model file: {}", cfg.model_path));
            }
        } else if cfg.models_dir.trim().is_empty() {
            return Err("Models directory is not configured for Router Mode".into());
        }

        if !port_available(&cfg.host, cfg.port) {
            return Err(port_conflict_message(cfg.port));
        }

        let help = fetch_server_help(&exe);
        let (args, skipped) = filter_args_by_help(&build_server_args(cfg), &help);
        if help.trim().is_empty() {
            self.append_log(
                "[warn] Could not read llama-server --help; launching with all configured flags."
                    .into(),
            );
        }
        for flag in &skipped {
            self.append_log(format!(
                "[warn] Skipping unsupported flag {flag} for this llama-server build."
            ));
        }
        let mut cmd = hidden_command(&exe.to_string_lossy());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            cmd.process_group(0);
        }
        cmd.args(&args)
            .current_dir(bin_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if let Ok(existing_path) = std::env::var("PATH") {
            let sep = if cfg!(target_os = "windows") {
                ";"
            } else {
                ":"
            };
            cmd.env("PATH", format!("{}{sep}{existing_path}", bin_dir.display()));
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start llama-server: {e}"))?;

        if let Some(stdout) = child.stdout.take() {
            spawn_log_reader(stdout, self.log_store.clone(), self.log_source.clone());
        }

        if let Some(stderr) = child.stderr.take() {
            spawn_log_reader(stderr, self.log_store.clone(), self.log_source.clone());
        }

        let pid = child.id();
        self.append_log(format!(
            "[runtime] Launching {} {} (pid {pid})",
            exe.display(),
            args.join(" ")
        ));
        self.append_log(format!("[runtime] llama-server pid {pid}"));

        #[cfg(windows)]
        let job = match JobHandle::create() {
            Some(job) => {
                if job.assign(&child) {
                    Some(job)
                } else {
                    self.append_log(
                        "[warn] Could not assign llama-server to a Job Object; falling back to a hard kill on exit."
                            .into(),
                    );
                    None
                }
            }
            None => {
                self.append_log(
                    "[warn] Could not create a Job Object; falling back to a hard kill on exit."
                        .into(),
                );
                None
            }
        };

        *self.child.lock().unwrap() = Some(RunningChild {
            child,
            bin_dir: bin_dir.to_path_buf(),
            pid,
            #[cfg(windows)]
            job,
        });
        *self.started_at.lock().unwrap() = Some(Instant::now());
        self.running.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub fn stop(&self) {
        let running = self.child.lock().ok().and_then(|mut guard| guard.take());
        // Flip the flag first so the log poller stops while we wait for exit.
        self.running.store(false, Ordering::SeqCst);
        self.poller_wake.1.notify_all();
        if let Some(mut running) = running {
            self.append_log(format!(
                "[runtime] Stopping llama-server (pid {})",
                running.pid
            ));
            running.graceful_stop(Duration::from_millis(1500));
        }
        *self.started_at.lock().unwrap() = None;
    }

    pub fn poll_alive(&self) -> bool {
        let mut alive = false;
        if let Ok(mut guard) = self.child.lock()
            && let Some(running) = guard.as_mut()
        {
            match running.child.try_wait() {
                Ok(None) => alive = true,
                Ok(Some(status)) => {
                    self.append_log(format!("[runtime] llama-server exited with {status}"));
                    *guard = None;
                }
                Err(_) => {
                    *guard = None;
                }
            }
        }
        self.running.store(alive, Ordering::SeqCst);
        alive
    }

    pub fn pid(&self) -> Option<u32> {
        let mut guard = self.child.lock().ok()?;
        let running = guard.as_mut()?;
        match running.child.try_wait() {
            Ok(None) => Some(running.pid),
            _ => None,
        }
    }

    pub fn started_at_elapsed(&self) -> Option<Duration> {
        self.started_at
            .lock()
            .ok()
            .and_then(|started| started.map(|instant| instant.elapsed()))
    }

    /// Returns the directory of the executable currently running, if any.
    /// Used before deleting a backend so an in-use install is stopped first.
    pub fn running_bin_dir(&self) -> Option<PathBuf> {
        let mut guard = self.child.lock().ok()?;
        let running = guard.as_mut()?;
        match running.child.try_wait() {
            Ok(None) => Some(running.bin_dir.clone()),
            _ => None,
        }
    }
}

impl Drop for ServerRuntime {
    fn drop(&mut self) {
        // Shutdown must not wait for a graceful timeout.
        if let Ok(guard) = self.child.get_mut()
            && let Some(mut running) = guard.take()
        {
            running.force_terminate();
        }
        self.running.store(false, Ordering::SeqCst);
    }
}

fn file_name_contains(bin_dir: &Path, needle: &str) -> bool {
    fs::read_dir(bin_dir).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            e.file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains(needle)
        })
    })
}

fn infer_backend_variant(bin_dir: &Path) -> String {
    if let Some(name) = bin_dir.file_name().and_then(|n| n.to_str())
        && let Some((_, suffix)) = name.rsplit_once('-')
    {
        let suffix = suffix.to_ascii_lowercase();
        if ["cuda", "vulkan", "rocm", "metal", "cpu"].contains(&suffix.as_str()) {
            return suffix;
        }
    }
    if file_name_contains(bin_dir, "ggml-cuda") || file_name_contains(bin_dir, "cudart") {
        return "cuda".into();
    }
    if file_name_contains(bin_dir, "ggml-vulkan") {
        return "vulkan".into();
    }
    if file_name_contains(bin_dir, "ggml-rocm") {
        return "rocm".into();
    }
    "cpu".into()
}

fn vulkan_loader_present(bin_dir: &Path) -> bool {
    if cfg!(target_os = "windows") {
        if bin_dir.join("vulkan-1.dll").exists() {
            return true;
        }
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        return Path::new(&root)
            .join("System32")
            .join("vulkan-1.dll")
            .exists();
    }
    if cfg!(target_os = "linux") {
        return [
            "/usr/lib64/libvulkan.so.1",
            "/usr/lib/x86_64-linux-gnu/libvulkan.so.1",
            "/usr/lib/aarch64-linux-gnu/libvulkan.so.1",
            "/usr/lib/libvulkan.so.1",
        ]
        .iter()
        .any(|p| Path::new(p).exists());
    }
    true
}

fn push_lib_check(report: &mut Vec<String>, present: bool, ok: &str, missing: String) {
    if present {
        report.push(ok.to_string());
    } else {
        report.push(missing);
    }
}

pub fn backend_binary_healthy(bin_dir: &Path) -> bool {
    if !bin_dir.join(server_exe_name()).exists() {
        return false;
    }
    match infer_backend_variant(bin_dir).as_str() {
        "cuda" => {
            file_name_contains(bin_dir, "ggml-cuda")
                && (!cfg!(target_os = "windows")
                    || (file_name_contains(bin_dir, "cudart")
                        && file_name_contains(bin_dir, "cublas")))
        }
        "vulkan" => {
            file_name_contains(bin_dir, "ggml-vulkan")
                && (cfg!(target_os = "macos") || vulkan_loader_present(bin_dir))
        }
        "rocm" => {
            file_name_contains(bin_dir, "ggml-rocm")
                && (!cfg!(target_os = "linux")
                    || Path::new("/dev/kfd").exists()
                    || Path::new("/opt/rocm").exists())
        }
        _ => true,
    }
}

pub fn run_troubleshoot_checks(app_data_dir: &Path, bin_dir: &Path, port: u16) -> Vec<String> {
    let mut report = Vec::new();
    report.push(format!("[diag] App data dir: {}", app_data_dir.display()));
    let exe = bin_dir.join(server_exe_name());
    if exe.exists() {
        report.push(format!("[diag] OK: Binary found at {}", exe.display()));
    } else {
        report.push(format!(
            "[diag] MISSING: {} not found in {}",
            server_exe_name(),
            bin_dir.display()
        ));
    }
    match infer_backend_variant(bin_dir).as_str() {
        "cuda" => {
            push_lib_check(
                &mut report,
                file_name_contains(bin_dir, "ggml-cuda"),
                "[diag] OK: CUDA backend library (ggml-cuda) present",
                format!(
                    "[diag] MISSING: CUDA backend library (ggml-cuda) not found in {}",
                    bin_dir.display()
                ),
            );
            if cfg!(target_os = "windows") {
                push_lib_check(
                    &mut report,
                    file_name_contains(bin_dir, "cudart"),
                    "[diag] OK: CUDA runtime (cudart) present",
                    "[diag] MISSING: CUDA runtime (cudart) not found; reinstall the CUDA backend"
                        .into(),
                );
                push_lib_check(
                    &mut report,
                    file_name_contains(bin_dir, "cublas"),
                    "[diag] OK: CUDA BLAS library (cublas) present",
                    "[diag] MISSING: CUDA BLAS library (cublas) not found; reinstall the CUDA backend".into(),
                );
            }
        }
        "vulkan" => {
            push_lib_check(
                &mut report,
                file_name_contains(bin_dir, "ggml-vulkan"),
                "[diag] OK: Vulkan backend library (ggml-vulkan) present",
                format!(
                    "[diag] MISSING: Vulkan backend library (ggml-vulkan) not found in {}",
                    bin_dir.display()
                ),
            );
            if !cfg!(target_os = "macos") {
                push_lib_check(
                    &mut report,
                    vulkan_loader_present(bin_dir),
                    "[diag] OK: Vulkan loader present",
                    "[diag] MISSING: Vulkan loader not found; install the GPU driver".into(),
                );
            }
        }
        "rocm" => {
            push_lib_check(
                &mut report,
                file_name_contains(bin_dir, "ggml-rocm"),
                "[diag] OK: ROCm backend library present",
                format!(
                    "[diag] MISSING: ROCm backend library not found in {}",
                    bin_dir.display()
                ),
            );
            if cfg!(target_os = "linux") {
                push_lib_check(
                    &mut report,
                    Path::new("/dev/kfd").exists() || Path::new("/opt/rocm").exists(),
                    "[diag] OK: ROCm driver present",
                    "[diag] MISSING: ROCm driver not found (/dev/kfd or /opt/rocm)".into(),
                );
            }
        }
        "metal" => {
            report.push("[diag] OK: Metal backend needs no extra GPU runtime libraries".into());
        }
        _ => {
            report.push("[diag] OK: CPU backend needs no GPU runtime libraries".into());
        }
    }
    match std::net::TcpListener::bind(("127.0.0.1", port)) {
        Ok(listener) => {
            drop(listener);
            report.push(format!("[diag] OK: Port {port} is available"));
        }
        Err(_) => {
            report.push(format!(
                "[diag] BUSY: Port {port} is already in use (either llama-server is running or another app owns it)"
            ));
        }
    }
    let dest = app_data_dir.join("backends");
    if !dest.is_dir() {
        report.push(format!(
            "[diag] MISSING: Install destination {} does not exist",
            dest.display()
        ));
    } else {
        let probe = dest.join(".diag-write-test");
        let _ = fs::remove_file(&probe);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&probe)
        {
            Ok(_) => {
                let _ = fs::remove_file(&probe);
                report.push(format!(
                    "[diag] OK: Install destination {} is writable",
                    dest.display()
                ));
            }
            Err(e) => {
                report.push(format!(
                    "[diag] DENIED: Cannot write to install destination {}: {e}",
                    dest.display()
                ));
            }
        }
    }
    let check_lines = [
        "[diag] OK:",
        "[diag] MISSING:",
        "[diag] BUSY:",
        "[diag] DENIED:",
    ];
    let total = report
        .iter()
        .filter(|l| check_lines.iter().any(|p| l.starts_with(p)))
        .count();
    let ok = report
        .iter()
        .filter(|l| l.starts_with("[diag] OK:"))
        .count();
    report.push(format!(
        "[diag] Checks: {total} ({ok} ok, {} need attention)",
        total - ok
    ));
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_gpu_and_cpu_args_accurately() {
        let mut cfg = ServerConfig {
            model_path: "models/qwen.gguf".into(),
            execution_mode: "gpu".into(),
            gpu_layers: 99,
            flash_attention: true,
            ..Default::default()
        };
        let args = build_server_args(&cfg);
        assert!(args.windows(2).any(|w| w == ["-ngl", "99"]));
        assert!(args.windows(2).any(|w| w == ["-fa", "auto"]));
        assert!(!args.contains(&"--device".to_string()));

        cfg.execution_mode = "cpu".into();
        let cpu_args = build_server_args(&cfg);
        assert!(cpu_args.windows(2).any(|w| w == ["-ngl", "0"]));
        assert!(cpu_args.windows(2).any(|w| w == ["--device", "none"]));
    }

    #[test]
    fn reasoning_off_disables_thinking() {
        let mut cfg = ServerConfig {
            model_path: "models/qwen.gguf".into(),
            ..Default::default()
        };

        // Default/auto must not emit any reasoning flag.
        let auto_args = build_server_args(&cfg);
        assert!(!auto_args.iter().any(|a| a == "--reasoning"));
        assert!(!auto_args.iter().any(|a| a == "--reasoning-effort"));

        cfg.reasoning_effort = "off".into();
        let off_args = build_server_args(&cfg);
        assert!(off_args.windows(2).any(|w| w == ["--reasoning", "off"]));
        assert!(!off_args.iter().any(|a| a == "--reasoning-effort"));

        cfg.reasoning_effort = "high".into();
        let high_args = build_server_args(&cfg);
        assert!(
            high_args
                .windows(2)
                .any(|w| w == ["--reasoning-effort", "high"])
        );
    }

    #[test]
    fn saved_config_round_trips_to_launch_args() {
        // Per-model config is authoritative at launch: distinctive saved
        // values must reach build_server_args unchanged.
        let cfg = ServerConfig {
            model_path: "models/roundtrip.gguf".into(),
            host: "127.0.0.1".into(),
            port: 18099,
            context_size: 16384,
            cache_type_k: "q8_0".into(),
            cache_type_v: "q4_0".into(),
            device: "Vulkan0".into(),
            main_gpu: 1,
            execution_mode: "gpu".into(),
            gpu_layers: 42,
            ..Default::default()
        };

        let args = build_server_args(&cfg);
        assert!(args.windows(2).any(|w| w == ["-c", "16384"]));
        assert!(args.windows(2).any(|w| w == ["--cache-type-k", "q8_0"]));
        assert!(args.windows(2).any(|w| w == ["--cache-type-v", "q4_0"]));
        assert!(args.windows(2).any(|w| w == ["--device", "Vulkan0"]));
        assert!(args.windows(2).any(|w| w == ["--main-gpu", "1"]));
        assert!(args.windows(2).any(|w| w == ["--port", "18099"]));

        let dir = std::env::temp_dir().join(format!("llama-manager-test-{}", std::process::id()));
        save_model_config(&dir, Path::new(&cfg.model_path), &cfg).unwrap();
        let loaded = load_model_profiles(&dir, Path::new(&cfg.model_path)).active_config();
        assert_eq!(loaded.context_size, 16384);
        assert_eq!(loaded.cache_type_k, "q8_0");
        assert_eq!(loaded.cache_type_v, "q4_0");
        assert_eq!(loaded.device, "Vulkan0");
        assert_eq!(loaded.main_gpu, 1);
        assert_eq!(loaded.port, 18099);
        let _ = std::fs::remove_dir_all(&dir);
    }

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
    fn active_profile_reaches_launch_args() {
        let dir = profiles_test_dir("args");
        let model_path = dir.join("args.gguf");
        let mut set = load_model_profiles(&dir, &model_path);
        let cfg = ServerConfig {
            model_path: model_path.to_string_lossy().to_string(),
            port: 18123,
            context_size: 16384,
            cache_type_k: "q8_0".into(),
            cache_type_v: "q4_0".into(),
            device: "Vulkan0".into(),
            main_gpu: 1,
            ..Default::default()
        };
        create_profile(&mut set, "Launch", cfg).unwrap();

        let args = build_server_args(&set.active_config());
        assert!(args.windows(2).any(|w| w == ["-c", "16384"]));
        assert!(args.windows(2).any(|w| w == ["--cache-type-k", "q8_0"]));
        assert!(args.windows(2).any(|w| w == ["--device", "Vulkan0"]));
        assert!(args.windows(2).any(|w| w == ["--main-gpu", "1"]));
        assert!(args.windows(2).any(|w| w == ["--port", "18123"]));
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

    #[test]
    fn filter_args_skips_unsupported_flags_and_values() {
        let help = "-c, --ctx-size N\n--port PORT\n-m, --model FNAME\n--mlock\n";
        let args: Vec<String> = [
            "-m",
            "model.gguf",
            "-c",
            "8192",
            "--cache-type-k",
            "q8_0",
            "--mlock",
            "--port",
            "18080",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();

        let (kept, skipped) = filter_args_by_help(&args, help);
        assert_eq!(
            kept,
            vec![
                "-m",
                "model.gguf",
                "-c",
                "8192",
                "--mlock",
                "--port",
                "18080"
            ]
        );
        assert_eq!(skipped, vec!["--cache-type-k"]);

        let (kept, skipped) = filter_args_by_help(&args, "-c, --ctx-size N\n");
        assert!(kept.windows(2).any(|w| w == ["--port", "18080"]));
        assert!(kept.windows(2).any(|w| w == ["-m", "model.gguf"]));
        assert!(skipped.contains(&"--cache-type-k".to_string()));
    }

    #[test]
    fn filter_args_handles_empty_help_and_boolean_flags() {
        let args: Vec<String> = ["--jinja", "--port", "18080", "-n", "-1"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        let (kept, skipped) = filter_args_by_help(&args, "");
        assert_eq!(kept, args);
        assert!(skipped.is_empty());

        let (kept, skipped) = filter_args_by_help(&args, "--port PORT\n");
        assert_eq!(kept, vec!["--port", "18080"]);
        assert_eq!(skipped, vec!["--jinja", "-n"]);
    }

    #[test]
    fn lan_bind_hosts_are_detected() {
        assert!(is_lan_bind_host("0.0.0.0"));
        assert!(is_lan_bind_host(" 0.0.0.0 "));
        assert!(is_lan_bind_host("::"));
        assert!(is_lan_bind_host("*"));
        assert!(!is_lan_bind_host("127.0.0.1"));
        assert!(!is_lan_bind_host("localhost"));
        assert!(!is_lan_bind_host(""));
    }

    #[test]
    fn log_sequence_tracks_appends_and_clears() {
        let store = Arc::new(Mutex::new(LogStore::new()));
        let runtime = ServerRuntime::new(
            store.clone(),
            InstanceSnapshot {
                id: 1,
                name: "ModelA".to_string(),
                port: 8080,
            },
        );

        runtime.append_log("first".into());
        {
            let locked = store.lock().unwrap();
            let lines = locked.query(&crate::backend::log_store::LogQuery::default());
            assert_eq!(lines.len(), 1);
            assert!(lines[0].is_app());
            assert_eq!(lines[0].raw, "first");
            assert!(locked.raw_lines(1).is_empty());
        }

        let after_append = store.lock().unwrap().version();
        store
            .lock()
            .unwrap()
            .clear(crate::backend::log_store::LogSegment::Server);
        assert_eq!(store.lock().unwrap().len(), 1);
        store
            .lock()
            .unwrap()
            .clear(crate::backend::log_store::LogSegment::All);
        assert!(store.lock().unwrap().is_empty());
        assert!(store.lock().unwrap().version() > after_append);
    }

    fn diag_temp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "llama-manager-diag-{tag}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_backend(root: &Path, id: &str, extra_files: &[&str]) -> PathBuf {
        let bin = root.join("backends").join(id);
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join(server_exe_name()), b"exe").unwrap();
        for f in extra_files {
            fs::write(bin.join(f), b"dll").unwrap();
        }
        bin
    }

    #[test]
    fn diagnostics_report_missing_cuda_runtime_libs() {
        let root = diag_temp_dir("cuda-missing");
        let bin = make_backend(&root, "b1-cuda", &[]);
        let lines = run_troubleshoot_checks(&root, &bin, 0);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("MISSING") && l.contains("ggml-cuda")),
            "{lines:?}"
        );
        if cfg!(target_os = "windows") {
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains("MISSING") && l.contains("cudart")),
                "{lines:?}"
            );
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains("MISSING") && l.contains("cublas")),
                "{lines:?}"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn diagnostics_accept_present_vulkan_libs() {
        let root = diag_temp_dir("vulkan-ok");
        let bin = make_backend(&root, "b1-vulkan", &["ggml-vulkan.dll", "vulkan-1.dll"]);
        let lines = run_troubleshoot_checks(&root, &bin, 0);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("OK") && l.contains("ggml-vulkan")),
            "{lines:?}"
        );
        let bin = make_backend(&root, "b2-vulkan", &[]);
        let lines = run_troubleshoot_checks(&root, &bin, 0);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("MISSING") && l.contains("ggml-vulkan")),
            "{lines:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn diagnostics_cpu_backend_needs_no_gpu_libs() {
        let root = diag_temp_dir("cpu-ok");
        let bin = make_backend(&root, "b1-cpu", &[]);
        let lines = run_troubleshoot_checks(&root, &bin, 0);
        assert!(
            !lines
                .iter()
                .any(|l| l.contains("MISSING") && l.contains("ggml-")),
            "{lines:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn diagnostics_checks_install_destination_writable() {
        let root = diag_temp_dir("perm-ok");
        let bin = make_backend(&root, "b1-cpu", &[]);
        let lines = run_troubleshoot_checks(&root, &bin, 0);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("OK") && l.contains("backends")),
            "{lines:?}"
        );
        assert!(!root.join("backends").join(".diag-write-test").exists());

        let bare = diag_temp_dir("perm-missing");
        let bin = bare.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join(server_exe_name()), b"exe").unwrap();
        let lines = run_troubleshoot_checks(&bare, &bin, 0);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("MISSING") && l.contains("backends")),
            "{lines:?}"
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&bare);
    }

    #[test]
    fn backend_binary_health_follows_variant_libs() {
        let root = diag_temp_dir("healthy");
        assert!(backend_binary_healthy(&make_backend(&root, "b1-cpu", &[])));
        assert!(!backend_binary_healthy(&make_backend(
            &root,
            "b2-cuda",
            &[]
        )));
        assert!(!backend_binary_healthy(&make_backend(
            &root,
            "b3-vulkan",
            &[]
        )));
        if !cfg!(target_os = "linux") {
            assert!(backend_binary_healthy(&make_backend(
                &root,
                "b4-vulkan",
                &["ggml-vulkan.dll", "vulkan-1.dll"]
            )));
        }
        assert!(!backend_binary_healthy(
            &root.join("backends").join("gone-cpu")
        ));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn diagnostics_summary_count_matches_check_lines() {
        let root = diag_temp_dir("summary");
        let bin = make_backend(&root, "b1-cpu", &[]);
        let lines = run_troubleshoot_checks(&root, &bin, 0);
        let check_lines = lines
            .iter()
            .filter(|l| {
                l.starts_with("[diag] OK:")
                    || l.starts_with("[diag] MISSING:")
                    || l.starts_with("[diag] BUSY:")
                    || l.starts_with("[diag] DENIED:")
            })
            .count();
        let summary = lines
            .iter()
            .find(|l| l.starts_with("[diag] Checks:"))
            .unwrap_or_else(|| panic!("no summary line in {lines:?}"));
        let reported: usize = summary
            .split_whitespace()
            .nth(2)
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("unparseable summary: {summary}"));
        assert_eq!(reported, check_lines, "{lines:?}");
        assert!(check_lines >= 4, "{lines:?}");
        let _ = fs::remove_dir_all(&root);
    }
}
