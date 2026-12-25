use std::path::PathBuf;
use std::sync::{Arc, Mutex, atomic::Ordering};
use std::time::{Duration, Instant};

use crate::backend::gguf_parser::DetectedModelParams;
use crate::backend::log_parse::{self, MemoryPlan};
use crate::backend::log_store::{InstanceSnapshot, LogStore};
use crate::backend::models_mgr;
use crate::models::RuntimePhase;

use super::instance::{InstanceLaunch, InstanceLive, Profile, ServerInstance, reserve_port};
use super::launch_args::{ServerConfig, conflicting_extra_flags, is_lan_bind_host};
use super::metrics::{HealthState, fetch_health, sample};
#[cfg(test)]
use super::runtime::{FakeAdapter, RuntimeAdapter};
use super::runtime::{ServerRuntime, path_exists};

pub enum PreflightOutcome {
    Ready,
    Blocked {
        title: &'static str,
        message: String,
        log: Option<String>,
        warning: bool,
    },
    LanConfirmationRequired {
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchWarning {
    VramExceeds { needed: u64, free: u64 },
}

pub struct StartRequest {
    pub bin_dir: PathBuf,
    pub config: ServerConfig,
    pub profile: Profile,
    pub gpu: Option<usize>,
    pub params: Option<DetectedModelParams>,
    pub size: Option<u64>,
    pub free_vram: Option<u64>,
}

pub struct StartedInstance {
    pub id: u64,
    pub port: u16,
    pub short_name: String,
    pub warnings: Vec<LaunchWarning>,
}

pub enum StartOutcome {
    Started(StartedInstance),
    Failed(String),
}

pub struct StoppedInstance {
    pub short_name: String,
    pub port: u16,
}

pub struct Supervisor {
    instances: Vec<ServerInstance>,
    next_id: u64,
    #[cfg(test)]
    adapter: Option<Arc<dyn RuntimeAdapter>>,
}

impl Default for Supervisor {
    fn default() -> Self {
        Self::new()
    }
}

impl Supervisor {
    pub fn new() -> Self {
        Self {
            instances: Vec::new(),
            next_id: 1,
            #[cfg(test)]
            adapter: None,
        }
    }

    #[cfg(test)]
    pub(super) fn with_adapter(adapter: Arc<dyn RuntimeAdapter>) -> Self {
        Self {
            adapter: Some(adapter),
            ..Self::new()
        }
    }

    #[cfg(test)]
    pub(crate) fn push_for_test(&mut self, instance: ServerInstance) {
        self.instances.push(instance);
    }

    #[cfg(test)]
    pub(crate) fn first_mut_for_test(&mut self) -> Option<&mut ServerInstance> {
        self.instances.first_mut()
    }

    pub fn instances(&self) -> &[ServerInstance] {
        &self.instances
    }

    pub fn len(&self) -> usize {
        self.instances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    pub fn instance(&self, id: u64) -> Option<&ServerInstance> {
        self.instances.iter().find(|i| i.id == id)
    }

    pub fn used_ports(&self) -> Vec<u16> {
        self.instances.iter().map(|i| i.port).collect()
    }

    pub fn pids(&self) -> Vec<u32> {
        self.instances
            .iter()
            .filter_map(|i| i.runtime.pid())
            .collect()
    }

    pub fn preflight(cfg: &ServerConfig, lan_pending: bool) -> PreflightOutcome {
        let conflicting = conflicting_extra_flags(cfg, &path_exists);
        if !conflicting.is_empty() {
            let msg = format!(
                "Extra arguments contain flags the app manages: {}. Set them with the app's own controls instead.",
                conflicting.join(", ")
            );
            return PreflightOutcome::Blocked {
                title: "Invalid Extra Arguments",
                log: Some(format!("[error] {msg}")),
                message: msg,
                warning: false,
            };
        }
        if models_mgr::is_projector_file(std::path::Path::new(&cfg.model_path)) {
            let msg = "Selected file is a vision projector (mmproj), not a main model. Choose a .gguf model and put the projector in Models → Vision Projector (--mmproj).";
            return PreflightOutcome::Blocked {
                title: "Invalid Model",
                log: Some(format!("[error] {msg}")),
                message: msg.to_string(),
                warning: false,
            };
        }
        if cfg.model_path.is_empty() {
            return PreflightOutcome::Blocked {
                title: "No Model Selected",
                log: None,
                message: "Choose a model before starting a server.".to_string(),
                warning: true,
            };
        }
        if is_lan_bind_host(&cfg.host) && !lan_pending {
            return PreflightOutcome::LanConfirmationRequired {
                message: format!(
                    "Host {} exposes the API on all network interfaces. Press Start again to confirm.",
                    cfg.host
                ),
            };
        }
        PreflightOutcome::Ready
    }

    fn make_runtime(
        &self,
        log_store: &Arc<Mutex<LogStore>>,
        snapshot: InstanceSnapshot,
    ) -> Arc<ServerRuntime> {
        #[cfg(test)]
        if let Some(adapter) = &self.adapter {
            return Arc::new(ServerRuntime::with_adapter(
                log_store.clone(),
                snapshot,
                adapter.clone(),
            ));
        }
        Arc::new(ServerRuntime::new(log_store.clone(), snapshot))
    }

    pub fn start(
        &mut self,
        log_store: &Arc<Mutex<LogStore>>,
        mut req: StartRequest,
    ) -> StartOutcome {
        req.config.port = reserve_port(&req.config.host, req.config.port, &self.used_ports());
        let plan: MemoryPlan =
            log_parse::estimate_memory(req.size, req.params.as_ref(), &req.config);
        let mut warnings = Vec::new();
        if let (Some(total), Some(free)) = (plan.total, req.free_vram)
            && total > free
        {
            warnings.push(LaunchWarning::VramExceeds {
                needed: total,
                free,
            });
        }
        let id = self.next_id;
        self.next_id += 1;
        let runtime = self.make_runtime(
            log_store,
            InstanceSnapshot {
                id,
                name: super::instance::short_model_name(&req.config.model_path),
                port: req.config.port,
            },
        );
        if let Err(error) = runtime.start(&req.bin_dir, &req.config) {
            if let Ok(mut store) = log_store.lock() {
                store.clear_instance(id);
            }
            return StartOutcome::Failed(error);
        }
        let pid = runtime.pid().unwrap_or(0);
        let live = Arc::new(Mutex::new(InstanceLive::default()));
        let instance = ServerInstance::new(InstanceLaunch {
            id,
            config: req.config.clone(),
            profile: req.profile,
            gpu: req.gpu,
            params: req.params,
            size: req.size,
            plan,
            runtime: runtime.clone(),
            gpu_pid: pid,
            live,
        });
        let started = StartedInstance {
            id,
            port: req.config.port,
            short_name: instance.short_name.clone(),
            warnings,
        };
        self.instances.push(instance);
        StartOutcome::Started(started)
    }

    pub fn spawn_poller(&self, id: u64) {
        let Some(instance) = self.instance(id) else {
            return;
        };
        spawn_instance_poller(
            instance.host.clone(),
            instance.port,
            instance.runtime.clone(),
            instance.live.clone(),
        );
    }

    pub fn stop(&mut self, id: u64) -> Option<StoppedInstance> {
        let pos = self.instances.iter().position(|i| i.id == id)?;
        let server = self.instances.remove(pos);
        server.runtime.stop();
        Some(StoppedInstance {
            short_name: server.short_name.clone(),
            port: server.port,
        })
    }

    pub fn stop_all(&mut self) -> usize {
        let count = self.instances.len();
        for server in self.instances.drain(..) {
            server.runtime.stop();
        }
        count
    }

    pub fn mark_test_pending(&mut self, id: u64) -> bool {
        let Some(server) = self.instances.iter_mut().find(|i| i.id == id) else {
            return false;
        };
        server.test_pending = true;
        server
            .runtime
            .append_log("[runtime] Sending test request".into());
        true
    }

    pub fn complete_test_request(&mut self, id: u64, result: &Result<String, String>) -> bool {
        let Some(server) = self.instances.iter_mut().find(|i| i.id == id) else {
            return false;
        };
        server.test_pending = false;
        match result {
            Ok(text) => server
                .runtime
                .append_log(format!("[runtime] Test response: {text}")),
            Err(error) => server
                .runtime
                .append_log(format!("[error] Test request failed: {error}")),
        }
        true
    }

    pub fn tick(&mut self, log_store: &Arc<Mutex<LogStore>>) -> bool {
        let mut changed = false;
        for inst in &mut self.instances {
            let alive = inst.runtime.poll_alive();
            if let Some(pid) = inst.runtime.pid() {
                inst.gpu_pid = pid;
            }
            if let Ok(store) = log_store.lock() {
                let version = store.instance_version(inst.id);
                if version != inst.log_version_seen {
                    inst.log_version_seen = version;
                    changed = true;
                    let lines = store.raw_lines(inst.id);
                    inst.log_memory = log_parse::parse_logs(&lines);
                    inst.refresh_memory();
                }
            }
            if let Ok(live) = inst.live.lock() {
                if live.seq != inst.sample_seq {
                    inst.sample_seq = live.seq;
                    let sampled_at = live.sampled_at;
                    let elapsed_secs = match (inst.last_sample_at, sampled_at) {
                        (Some(prev), Some(curr)) => {
                            curr.saturating_duration_since(prev).as_secs_f64()
                        }
                        _ => 0.0,
                    };
                    inst.last_sample_at = sampled_at;
                    let next = live.snapshot.clone();
                    let value = super::metrics::live_decode_tps(&inst.metrics, &next, elapsed_secs);
                    inst.metrics = next;
                    if inst.metrics.busy_slots.unwrap_or(0) > 0 && value > 0.0 {
                        inst.metrics.predicted_tps = Some(value);
                    }
                    inst.history.push_back(value);
                    if inst.history.len() > 60 {
                        inst.history.pop_front();
                    }
                    changed = true;
                }
                let elapsed = inst.uptime().as_secs();
                let next = match live.health {
                    HealthState::Ready => RuntimePhase::Ready,
                    HealthState::Loading => RuntimePhase::Loading,
                    HealthState::Unreachable if elapsed < 12 => RuntimePhase::Starting,
                    HealthState::Unreachable if alive => RuntimePhase::Loading,
                    HealthState::Unreachable => RuntimePhase::Error,
                };
                if next != inst.state {
                    inst.state = next;
                    changed = true;
                }
                if inst.state == RuntimePhase::Ready && !inst.ready_logged {
                    inst.ready_logged = true;
                    changed = true;
                    inst.runtime.append_log(format!(
                        "[runtime] {} is ready on port {}",
                        inst.short_name, inst.port
                    ));
                }
            }
            if !alive
                && matches!(
                    inst.state,
                    RuntimePhase::Starting | RuntimePhase::Loading | RuntimePhase::Ready
                )
            {
                inst.state = RuntimePhase::Error;
                changed = true;
                if !inst.exit_logged {
                    inst.exit_logged = true;
                    let snippet = log_store
                        .lock()
                        .map(|store| last_meaningful_error(&store.raw_lines(inst.id)))
                        .unwrap_or_default();
                    if snippet.is_empty() {
                        inst.runtime
                            .append_log(format!("[error] {} exited unexpectedly", inst.short_name));
                    } else {
                        inst.runtime.append_log(format!(
                            "[error] {} exited unexpectedly: {snippet}",
                            inst.short_name
                        ));
                    }
                }
            }
            if !inst.loading_warned
                && matches!(inst.state, RuntimePhase::Starting | RuntimePhase::Loading)
                && inst.uptime() >= Duration::from_secs(60)
            {
                inst.loading_warned = true;
                changed = true;
                inst.runtime.append_log(format!(
                    "[warn] {} is still loading after 60s; waiting for server health",
                    inst.short_name
                ));
            }
        }
        changed
    }
}

fn last_meaningful_error(lines: &[String]) -> String {
    const KEYWORDS: &[&str] = &[
        "error",
        "failed",
        "cudamalloc",
        "out of memory",
        "cannot open",
        "exception",
        "invalid",
        "dyld",
        "library not loaded",
        "shared libraries",
        "permission denied",
        "segmentation fault",
        "illegal instruction",
        "abort",
        "killed",
    ];
    let shorten = |line: &str| {
        if line.chars().count() > 160 {
            format!("{}...", line.chars().take(157).collect::<String>())
        } else {
            line.to_string()
        }
    };
    let usable = |line: &String| {
        let line = line.trim();
        !line.is_empty() && !line.starts_with("[System]")
    };
    for line in lines.iter().rev().filter(|line| usable(line)) {
        let lower = line.to_lowercase();
        if KEYWORDS.iter().any(|keyword| lower.contains(keyword)) {
            return shorten(line.trim());
        }
    }
    lines
        .iter()
        .rev()
        .find(|line| usable(line))
        .map(|line| shorten(line.trim()))
        .unwrap_or_default()
}

fn spawn_instance_poller(
    host: String,
    port: u16,
    runtime: Arc<ServerRuntime>,
    live: Arc<Mutex<InstanceLive>>,
) {
    if runtime.polling.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let mut tick = 0u32;
        loop {
            runtime.wait_for_tick(Duration::from_millis(500));
            if !runtime.poll_alive() {
                break;
            }
            let health = fetch_health(&host, port);
            if health == HealthState::Ready && tick.is_multiple_of(4) {
                let snapshot = sample(&host, port);
                let sampled_at = Instant::now();
                if let Ok(mut slot) = live.lock() {
                    slot.snapshot = snapshot;
                    slot.sampled_at = Some(sampled_at);
                    slot.seq = slot.seq.wrapping_add(1);
                }
            }
            if let Ok(mut slot) = live.lock() {
                slot.health = health;
            }
            tick = tick.wrapping_add(1);
            if tick > 172_800 {
                break;
            }
        }
        runtime.polling.store(false, Ordering::SeqCst);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::release::server_exe_name;
    use crate::backend::server::runtime::FakeState;
    use std::path::Path;

    fn fixture(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "llama-manager-supervisor-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let bin_dir = dir.join("bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        std::fs::write(bin_dir.join(server_exe_name()), b"exe").unwrap();
        let model_path = dir.join("model.gguf");
        std::fs::write(&model_path, vec![0u8; 1024 * 1024 + 1]).unwrap();
        (dir, bin_dir, model_path)
    }

    fn fake_supervisor(state: Arc<Mutex<FakeState>>, spawn_error: Option<String>) -> Supervisor {
        Supervisor::with_adapter(Arc::new(FakeAdapter {
            state,
            help: "-m, --model FNAME\n--host HOST\n--port PORT\n".into(),
            port_free: true,
            spawn_error,
            warnings: Vec::new(),
        }))
    }

    fn request(bin_dir: PathBuf, model_path: &Path, free_vram: Option<u64>) -> StartRequest {
        StartRequest {
            bin_dir,
            config: ServerConfig {
                model_path: model_path.to_string_lossy().to_string(),
                host: "127.0.0.1".into(),
                port: 18080,
                metrics: true,
                ..Default::default()
            },
            profile: Profile::Default,
            gpu: None,
            params: None,
            size: Some(1024 * 1024),
            free_vram,
        }
    }

    #[test]
    fn preflight_blocks_empty_projector_and_conflicting_flags() {
        let empty = ServerConfig::default();
        assert!(matches!(
            Supervisor::preflight(&empty, false),
            PreflightOutcome::Blocked {
                title: "No Model Selected",
                ..
            }
        ));

        let projector = ServerConfig {
            model_path: "C:/models/mmproj-Llama.gguf".into(),
            ..Default::default()
        };
        assert!(matches!(
            Supervisor::preflight(&projector, false),
            PreflightOutcome::Blocked {
                title: "Invalid Model",
                ..
            }
        ));

        let conflicting = ServerConfig {
            model_path: "C:/models/model.gguf".into(),
            extra_args: "--port 9999".into(),
            ..Default::default()
        };
        assert!(matches!(
            Supervisor::preflight(&conflicting, false),
            PreflightOutcome::Blocked {
                title: "Invalid Extra Arguments",
                ..
            }
        ));
    }

    #[test]
    fn preflight_requires_second_click_for_lan_hosts() {
        let lan = ServerConfig {
            model_path: "C:/models/model.gguf".into(),
            host: "0.0.0.0".into(),
            ..Default::default()
        };
        assert!(matches!(
            Supervisor::preflight(&lan, false),
            PreflightOutcome::LanConfirmationRequired { .. }
        ));
        assert!(matches!(
            Supervisor::preflight(&lan, true),
            PreflightOutcome::Ready
        ));
    }

    #[test]
    fn start_tick_and_stop_lifecycle_uses_fake_runtime_and_keeps_logs() {
        let (dir, bin_dir, model_path) = fixture("lifecycle");
        let store = Arc::new(Mutex::new(LogStore::new()));
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut supervisor = fake_supervisor(state.clone(), None);

        let outcome = supervisor.start(&store, request(bin_dir.clone(), &model_path, None));
        let StartOutcome::Started(started) = outcome else {
            panic!("expected started outcome");
        };
        assert_eq!(started.id, 1);
        assert_eq!(supervisor.len(), 1);
        assert_eq!(
            supervisor.instance(1).unwrap().state(),
            RuntimePhase::Starting
        );
        assert_eq!(supervisor.pids(), vec![4242]);

        store.lock().unwrap().append(
            crate::backend::log_store::LogSource::Server(InstanceSnapshot {
                id: 1,
                name: "model".into(),
                port: started.port,
            }),
            "server output line",
        );
        assert!(supervisor.tick(&store));

        let stopped = supervisor.stop(1).expect("instance present");
        assert_eq!(stopped.port, started.port);
        assert!(supervisor.is_empty());
        assert_eq!(state.lock().unwrap().graceful_stops, 1);
        let retained = store.lock().unwrap().raw_lines(1);
        assert!(
            retained
                .iter()
                .any(|line| line.contains("server output line")),
            "stopping must keep retained log lines: {retained:?}"
        );

        state.lock().unwrap().exit = None;
        let outcome = supervisor.start(&store, request(bin_dir.clone(), &model_path, None));
        let StartOutcome::Started(second) = outcome else {
            panic!("expected second started outcome");
        };
        state.lock().unwrap().exit = Some("exit status: 1".into());
        supervisor.tick(&store);
        assert_eq!(
            supervisor.instance(second.id).unwrap().state(),
            RuntimePhase::Error
        );
        let _ = supervisor.stop(second.id);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn start_warns_when_estimate_exceeds_free_vram() {
        let (dir, bin_dir, model_path) = fixture("vram");
        let store = Arc::new(Mutex::new(LogStore::new()));
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut supervisor = fake_supervisor(state, None);

        let outcome = supervisor.start(&store, request(bin_dir, &model_path, Some(1)));
        let StartOutcome::Started(started) = outcome else {
            panic!("expected started outcome");
        };
        assert!(
            started
                .warnings
                .iter()
                .any(|w| matches!(w, LaunchWarning::VramExceeds { free: 1, .. })),
            "expected VRAM warning, got {:?}",
            started.warnings
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn meaningful_error_search_prefers_latest_error_line() {
        let lines = vec![
            "[System] starting".to_string(),
            "error: failed to load model".to_string(),
            "still working".to_string(),
        ];
        assert_eq!(last_meaningful_error(&lines), "error: failed to load model");
    }

    #[test]
    fn meaningful_error_search_falls_back_and_shortens() {
        let long = "x".repeat(200);
        let lines = vec!["[System] starting".to_string(), long];
        let snippet = last_meaningful_error(&lines);
        assert_eq!(snippet.chars().count(), 160);
        assert!(snippet.ends_with("..."));
        assert!(last_meaningful_error(&[]).is_empty());
    }

    #[test]
    fn failed_start_registers_no_instance_and_clears_its_logs() {
        let (dir, bin_dir, model_path) = fixture("failed");
        let store = Arc::new(Mutex::new(LogStore::new()));
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut supervisor = fake_supervisor(state, Some("spawn failed".into()));

        let outcome = supervisor.start(&store, request(bin_dir.clone(), &model_path, None));
        assert!(matches!(outcome, StartOutcome::Failed(ref e) if e == "spawn failed"));
        assert!(supervisor.is_empty());
        assert!(store.lock().unwrap().raw_lines(1).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
