use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::backend::cmd_exec::{hidden_command, port_available};
use crate::backend::gguf_parser::DetectedModelParams;
use crate::backend::log_parse::{LogMemory, MemoryPlan, ModelMemory};
use crate::backend::release::server_exe_name;
use crate::models::RuntimePhase;

use super::launch_args::ServerConfig;
use super::metrics::{HealthState, RuntimeSnapshot};
use super::runtime::ServerRuntime;

/// Values written by the per-instance HTTP polling thread.
pub struct InstanceLive {
    pub health: HealthState,
    pub snapshot: RuntimeSnapshot,
    pub sampled_at: Option<Instant>,
    /// Increments whenever a fresh metrics snapshot is written, so the UI
    /// thread only appends one chart point per scrape.
    pub seq: u64,
}

impl Default for InstanceLive {
    fn default() -> Self {
        Self {
            health: HealthState::Unreachable,
            snapshot: RuntimeSnapshot::default(),
            sampled_at: None,
            seq: 0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GpuDevice {
    pub id: String,
    pub name: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

pub fn list_devices(bin_dir: &Path) -> Vec<GpuDevice> {
    let exe = bin_dir.join(server_exe_name());
    if !exe.exists() {
        return Vec::new();
    }
    let Ok(out) = hidden_command(&exe.to_string_lossy())
        .arg("--list-devices")
        .output()
    else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    parse_devices(&text)
}

fn parse_devices(text: &str) -> Vec<GpuDevice> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with("Available devices") {
                return None;
            }
            let (id, rest) = line.split_once(':')?;
            let rest = rest.trim();
            let (name, mem) = rest.rsplit_once(" (")?;
            let mem = mem.trim_end_matches(')');
            let mut parts = mem.split(',');
            let total = parse_mib(parts.next()?)?;
            let free = parts.next().and_then(parse_mib).unwrap_or(total);
            Some(GpuDevice {
                id: id.trim().to_string(),
                name: name.trim().to_string(),
                total_bytes: total,
                free_bytes: free,
            })
        })
        .collect()
}

fn parse_mib(value: &str) -> Option<u64> {
    let number = value.split_whitespace().next()?;
    number
        .parse::<u64>()
        .ok()
        .map(|mib| mib.saturating_mul(1024 * 1024))
}

/// Candidate port without touching the socket; used for previews.
pub fn next_port_candidate(preferred: u16, used: &[u16]) -> u16 {
    let mut port = preferred.max(1024);
    for _ in 0..1000 {
        if !used.contains(&port) {
            return port;
        }
        port = next_port(port);
    }
    preferred
}

/// Reserve a port that is free both in our instance list and on the OS.
pub fn reserve_port(host: &str, preferred: u16, used: &[u16]) -> u16 {
    let mut port = next_port_candidate(preferred, used);
    for _ in 0..200 {
        if !used.contains(&port) && port_available(host, port) {
            return port;
        }
        port = next_port(port);
    }
    port
}

fn next_port(port: u16) -> u16 {
    if port == u16::MAX { 8080 } else { port + 1 }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Profile {
    #[default]
    Default,
    LongContext,
    Fast,
}

impl Profile {
    pub fn from_label(label: &str) -> Self {
        match label.trim().to_ascii_lowercase().as_str() {
            "long context" => Profile::LongContext,
            "fast" => Profile::Fast,
            _ => Profile::Default,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Profile::Default => "Default",
            Profile::LongContext => "Long context",
            Profile::Fast => "Fast",
        }
    }

    pub fn context(self) -> u32 {
        match self {
            Profile::Default => 16 * 1024,
            Profile::LongContext => 32 * 1024,
            Profile::Fast => 8 * 1024,
        }
    }

    pub fn cache_type(self) -> &'static str {
        match self {
            Profile::Default => "f16",
            Profile::LongContext => "q8_0",
            Profile::Fast => "f16",
        }
    }
}

/// Pre-start preview used by the launcher chips and the GPU memory card.
#[derive(Clone, Debug, Default)]
pub struct LauncherPlan {
    pub profile: Profile,
    /// Context/KV from the per-model config, shown in launcher chips.
    pub context_size: u32,
    pub kv_type: String,
    pub gpu: Option<usize>,
    pub port: u16,
    pub estimate: MemoryPlan,
    pub free: Option<u64>,
    pub fits: Option<bool>,
}

#[derive(Clone)]
pub struct ServerInstance {
    pub id: u64,
    pub model_path: String,
    pub model_name: String,
    pub short_name: String,
    pub host: String,
    pub port: u16,
    pub gpu: Option<usize>,
    pub profile: Profile,
    pub context: u32,
    pub kv_type: String,
    pub layers: u32,
    pub(super) state: RuntimePhase,
    pub config: ServerConfig,
    pub runtime: Arc<ServerRuntime>,
    pub(super) metrics: RuntimeSnapshot,
    pub(super) history: VecDeque<f32>,
    pub(super) log_memory: LogMemory,
    pub(super) model_memory: ModelMemory,
    pub model_params: Option<DetectedModelParams>,
    pub model_size: Option<u64>,
    pub memory_plan: MemoryPlan,
    pub(super) gpu_pid: u32,
    pub live: Arc<Mutex<InstanceLive>>,
    pub(super) sample_seq: u64,
    pub(super) last_sample_at: Option<Instant>,
    pub(super) log_version_seen: u64,
    pub started_at: Instant,
    pub(super) test_pending: bool,
    pub(super) ready_logged: bool,
    pub(super) exit_logged: bool,
    pub(super) loading_warned: bool,
}

/// Everything needed to register a freshly started llama-server as an
/// instance. Grouped into a struct to keep `ServerInstance::new` readable.
pub struct InstanceLaunch {
    pub id: u64,
    pub config: ServerConfig,
    pub profile: Profile,
    pub gpu: Option<usize>,
    pub params: Option<DetectedModelParams>,
    pub size: Option<u64>,
    pub plan: MemoryPlan,
    pub runtime: Arc<ServerRuntime>,
    pub gpu_pid: u32,
    pub live: Arc<Mutex<InstanceLive>>,
}

impl ServerInstance {
    pub fn new(launch: InstanceLaunch) -> Self {
        let InstanceLaunch {
            id,
            config: cfg,
            profile,
            gpu,
            params,
            size,
            plan,
            runtime,
            gpu_pid,
            live,
        } = launch;
        let model_name = model_display_name(&cfg.model_path);
        let short_name = short_model_name(&cfg.model_path);
        Self {
            id,
            model_path: cfg.model_path.clone(),
            model_name,
            short_name,
            host: cfg.host.clone(),
            port: cfg.port,
            gpu,
            profile,
            context: cfg.context_size.max(1) as u32,
            kv_type: cfg.cache_type_k.clone(),
            layers: cfg.gpu_layers.max(0) as u32,
            state: RuntimePhase::Starting,
            config: cfg,
            runtime,
            metrics: RuntimeSnapshot::default(),
            history: VecDeque::with_capacity(60),
            log_memory: LogMemory::default(),
            model_memory: ModelMemory::default(),
            model_params: params,
            model_size: size,
            memory_plan: plan,
            gpu_pid,
            live,
            sample_seq: 0,
            last_sample_at: None,
            log_version_seen: 0,
            started_at: Instant::now(),
            test_pending: false,
            ready_logged: false,
            exit_logged: false,
            loading_warned: false,
        }
    }

    pub fn endpoint(&self) -> String {
        format!("http://{}:{}/v1", connect_host(&self.host), self.port)
    }

    pub fn uptime(&self) -> Duration {
        self.runtime
            .started_at_elapsed()
            .unwrap_or_else(|| self.started_at.elapsed())
    }

    pub fn state(&self) -> RuntimePhase {
        self.state
    }

    pub fn metrics(&self) -> &RuntimeSnapshot {
        &self.metrics
    }

    pub fn history(&self) -> &VecDeque<f32> {
        &self.history
    }

    pub fn test_pending(&self) -> bool {
        self.test_pending
    }

    #[cfg(test)]
    pub(crate) fn set_state_for_test(&mut self, state: RuntimePhase) {
        self.state = state;
    }

    #[cfg(test)]
    pub(crate) fn set_metrics_for_test(&mut self, metrics: RuntimeSnapshot) {
        self.metrics = metrics;
    }

    #[cfg(test)]
    pub(crate) fn set_test_pending_for_test(&mut self, pending: bool) {
        self.test_pending = pending;
    }

    pub fn is_ready(&self) -> bool {
        self.state == RuntimePhase::Ready
    }

    pub fn is_generating(&self) -> bool {
        self.is_ready() && self.metrics.busy_slots.unwrap_or(0) > 0
    }

    pub fn state_label(&self) -> &'static str {
        match self.state {
            RuntimePhase::Stopped => "Stopped",
            RuntimePhase::Starting => "Starting…",
            RuntimePhase::Loading => "Loading model…",
            RuntimePhase::Ready if self.is_generating() => "Generating",
            RuntimePhase::Ready => "Ready · idle",
            RuntimePhase::Stopping => "Stopping…",
            RuntimePhase::Error => "Error",
        }
    }

    pub fn context_percent(&self) -> Option<f32> {
        let used = self.metrics.ctx_used? as f32;
        let total = self.metrics.ctx_total? as f32;
        (total > 0.0).then(|| (used / total * 100.0).clamp(0.0, 100.0))
    }

    pub fn refresh_memory(&mut self) {
        self.model_memory = crate::backend::log_parse::build_model_memory(
            self.model_size,
            self.model_params.as_ref(),
            &self.config,
            &self.log_memory,
            None,
            None,
        );
    }

    /// Memory shown in the GPU memory bar: measured values when the model has
    /// loaded, otherwise the pre-start estimate.
    pub fn memory_total(&self) -> Option<u64> {
        self.model_memory.total.or(self.memory_plan.total)
    }

    pub fn memory_partial(&self) -> bool {
        self.model_memory.partial
    }
}

pub fn connect_host(host: &str) -> &str {
    let trimmed = host.trim();
    if trimmed.is_empty() || trimmed == "0.0.0.0" || trimmed == "::" {
        "127.0.0.1"
    } else {
        trimmed
    }
}

pub fn model_display_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
        .to_string()
}

pub fn short_model_name(path: &str) -> String {
    let file = model_display_name(path);
    let stem = file.strip_suffix(".gguf").unwrap_or(&file);
    let cut = stem
        .find(".Q")
        .or_else(|| stem.find("-Q"))
        .or_else(|| stem.find(".q"))
        .or_else(|| stem.find("-q"));
    match cut {
        Some(idx) if idx > 0 => stem[..idx].to_string(),
        _ => stem.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_device_list() {
        let text = "Available devices:\n  Vulkan0: AMD Radeon RX 6600 XT (8176 MiB, 7378 MiB free)\n  Vulkan1: AMD Radeon RX 6700 XT (12288 MiB, 11000 MiB free)\n";
        let devices = parse_devices(text);
        assert_eq!(devices.len(), 2);
        assert_eq!(devices[0].id, "Vulkan0");
        assert_eq!(devices[0].name, "AMD Radeon RX 6600 XT");
        assert_eq!(devices[0].total_bytes, 8176 * 1024 * 1024);
        assert_eq!(devices[0].free_bytes, 7378 * 1024 * 1024);
    }

    #[test]
    fn reserves_ports_around_used_ones() {
        assert_eq!(next_port_candidate(8080, &[]), 8080);
        assert_eq!(next_port_candidate(8080, &[8080]), 8081);
        assert_eq!(next_port_candidate(8080, &[8080, 8081]), 8082);
    }

    #[test]
    fn shortens_model_names() {
        assert_eq!(
            short_model_name("C:/models/Index-Translate-9B.Q4_K_M.gguf"),
            "Index-Translate-9B"
        );
        assert_eq!(
            short_model_name("C:/models/Llama-3.2-3B-Instruct-Q4_K_M.gguf"),
            "Llama-3.2-3B-Instruct"
        );
    }

    #[test]
    fn connect_host_normalizes_wildcard_bind_hosts() {
        assert_eq!(connect_host("127.0.0.1"), "127.0.0.1");
        assert_eq!(connect_host("0.0.0.0"), "127.0.0.1");
        assert_eq!(connect_host(" 0.0.0.0 "), "127.0.0.1");
        assert_eq!(connect_host("::"), "127.0.0.1");
        assert_eq!(connect_host(""), "127.0.0.1");
        assert_eq!(connect_host(" 10.0.0.5 "), "10.0.0.5");
        assert_eq!(connect_host("localhost"), "localhost");
    }

    #[test]
    fn maps_profile_labels() {
        assert_eq!(Profile::from_label("Long context"), Profile::LongContext);
        assert_eq!(Profile::from_label("Fast"), Profile::Fast);
        assert_eq!(Profile::from_label("Default"), Profile::Default);
        assert_eq!(Profile::LongContext.context(), 32 * 1024);
        assert_eq!(Profile::LongContext.cache_type(), "q8_0");
    }
}
