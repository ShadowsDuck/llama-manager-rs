use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

use super::cmd_exec::{hidden_command, listener_pid, port_available, process_name};
#[cfg(windows)]
use super::job_object::JobHandle;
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
            threads: 6,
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

pub fn load_model_config(app_data_dir: &Path, model_path: &Path) -> ServerConfig {
    let primary = model_config_path(app_data_dir, model_path);
    let fallback = PathBuf::from(format!("{}.llama.json", model_path.to_string_lossy()));

    for cand in [primary, fallback] {
        if let Ok(raw) = fs::read_to_string(&cand) {
            if let Ok(mut cfg) = serde_json::from_str::<ServerConfig>(&raw) {
                cfg.model_path = model_path.to_string_lossy().to_string();
                return cfg;
            }
        }
    }
    let mut cfg = ServerConfig::default();
    cfg.model_path = model_path.to_string_lossy().to_string();
    cfg
}

pub fn save_model_config(
    app_data_dir: &Path,
    model_path: &Path,
    cfg: &ServerConfig,
) -> Result<(), String> {
    let path = model_config_path(app_data_dir, model_path);
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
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

pub struct ServerRuntime {
    child: Mutex<Option<RunningChild>>,
    pub running: Arc<AtomicBool>,
    pub logs: Arc<Mutex<VecDeque<String>>>,
    pub started_at: Mutex<Option<Instant>>,
}

impl ServerRuntime {
    pub fn new() -> Self {
        Self {
            child: Mutex::new(None),
            running: Arc::new(AtomicBool::new(false)),
            logs: Arc::new(Mutex::new(VecDeque::with_capacity(600))),
            started_at: Mutex::new(None),
        }
    }

    pub fn append_log(&self, line: String) {
        if let Ok(mut logs) = self.logs.lock() {
            if logs.len() >= 600 {
                logs.pop_front();
            }
            logs.push_back(line);
        }
    }

    pub fn start(&self, bin_dir: &Path, cfg: &ServerConfig) -> Result<(), String> {
        self.stop();
        if let Ok(mut logs) = self.logs.lock() {
            logs.clear();
        }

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

        let args = build_server_args(cfg);
        self.append_log(format!(
            "[llama-manager] Launching {} {}",
            exe.display(),
            args.join(" ")
        ));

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
            let logs = self.logs.clone();
            std::thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    if let Ok(mut buf) = logs.lock() {
                        if buf.len() >= 600 {
                            buf.pop_front();
                        }
                        buf.push_back(line);
                    }
                }
            });
        }

        if let Some(stderr) = child.stderr.take() {
            let logs = self.logs.clone();
            std::thread::spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines().map_while(Result::ok) {
                    if let Ok(mut buf) = logs.lock() {
                        if buf.len() >= 600 {
                            buf.pop_front();
                        }
                        buf.push_back(line);
                    }
                }
            });
        }

        let pid = child.id();
        self.append_log(format!("[llama-manager] llama-server pid {pid}"));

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
        if let Some(mut running) = running {
            self.append_log(format!(
                "[llama-manager] Stopping llama-server (pid {})",
                running.pid
            ));
            running.graceful_stop(Duration::from_millis(1500));
        }
        *self.started_at.lock().unwrap() = None;
    }

    pub fn poll_alive(&self) -> bool {
        let mut alive = false;
        if let Ok(mut guard) = self.child.lock() {
            if let Some(running) = guard.as_mut() {
                match running.child.try_wait() {
                    Ok(None) => alive = true,
                    Ok(Some(status)) => {
                        self.append_log(format!(
                            "[llama-manager] llama-server exited with {status}"
                        ));
                        *guard = None;
                    }
                    Err(_) => {
                        *guard = None;
                    }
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
        if let Ok(guard) = self.child.get_mut() {
            if let Some(mut running) = guard.take() {
                running.force_terminate();
            }
        }
        self.running.store(false, Ordering::SeqCst);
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
    if cfg!(target_os = "windows") {
        let cuda_dll = bin_dir.join("ggml-cuda.dll");
        if cuda_dll.exists() {
            report.push(format!(
                "[diag] OK: CUDA backend DLL present ({})",
                cuda_dll.display()
            ));
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_gpu_and_cpu_args_accurately() {
        let mut cfg = ServerConfig::default();
        cfg.model_path = "models/qwen.gguf".into();
        cfg.execution_mode = "gpu".into();
        cfg.gpu_layers = 99;
        cfg.flash_attention = true;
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
        let mut cfg = ServerConfig::default();
        cfg.model_path = "models/qwen.gguf".into();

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
        let loaded = load_model_config(&dir, Path::new(&cfg.model_path));
        assert_eq!(loaded.context_size, 16384);
        assert_eq!(loaded.cache_type_k, "q8_0");
        assert_eq!(loaded.cache_type_v, "q4_0");
        assert_eq!(loaded.device, "Vulkan0");
        assert_eq!(loaded.main_gpu, 1);
        assert_eq!(loaded.port, 18099);
        let _ = std::fs::remove_dir_all(&dir);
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
}
