use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use gpui_kit::component::IndexPath;
use gpui_kit::component::input::InputState;
use gpui_kit::component::select::{SearchableVec, SelectEvent, SelectState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, ParentElement as _, SharedString, Styled as _, Window,
    div, px,
};

use crate::LlamaManagerApp;
use crate::backend::{
    download, gguf_parser, hardware, instance, log_parse, log_store, models_mgr, profiles, release,
    runtime_metrics,
    server_mgr::{self, ServerConfig},
    settings, updater,
};
use gpui_kit::component::{
    Sizable as _, WindowExt as _,
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::{DialogAction, DialogClose, DialogFooter},
};

use crate::models::{ExecMode, InstalledVersion, LocalModel, ReleaseEntry, Tab, ToastKind};

/// Compares two paths, tolerating separators/case and missing directories
/// (a partially deleted backend may no longer canonicalize).
fn same_dir(a: &Path, b: &Path) -> bool {
    let ca = a.canonicalize().unwrap_or_else(|_| a.to_path_buf());
    let cb = b.canonicalize().unwrap_or_else(|_| b.to_path_buf());
    if cfg!(windows) {
        ca.to_string_lossy()
            .eq_ignore_ascii_case(&cb.to_string_lossy())
    } else {
        ca == cb
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModelsScanCompletion {
    KeepSelection,
    LoadActiveConfig,
    SelectActiveAndLoad,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ScanSelection {
    Keep,
    Fallback(String),
    Clear,
}

fn build_local_models(
    disk_models: Vec<models_mgr::ModelInfo>,
    default_model: &str,
    selected_path: Option<&str>,
) -> Vec<LocalModel> {
    let mut models: Vec<LocalModel> = disk_models
        .into_iter()
        .map(|m| LocalModel {
            is_active: false,
            filename: m.name.into(),
            path: m.path,
            quant: m.quant.into(),
            size: m.size_formatted.into(),
            is_external: m.is_external,
        })
        .collect();
    let default_path = if default_model.is_empty() {
        None
    } else {
        models
            .iter()
            .find(|m| m.matches_default(default_model))
            .map(|m| m.path.clone())
    };
    let active = selected_path
        .filter(|selected| models.iter().any(|m| m.path == **selected))
        .map(str::to_string)
        .or(default_path)
        .or_else(|| models.first().map(|m| m.path.clone()));
    if let Some(active) = active {
        for m in &mut models {
            m.is_active = m.path == active;
        }
    }
    models
}

pub(crate) fn default_model_display_name(default_model: &str) -> &str {
    Path::new(default_model)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(default_model)
}

fn default_model_select_choices(
    models: &[LocalModel],
    default_model: &str,
) -> (Vec<SharedString>, Option<usize>) {
    if models.is_empty() {
        if default_model.is_empty() {
            return (vec!["No models installed".into()], Some(0));
        }
        let label = format!("{} (missing)", default_model_display_name(default_model));
        return (vec!["No models installed".into(), label.into()], Some(1));
    }
    let mut choices: Vec<SharedString> = models.iter().map(|m| m.filename.clone()).collect();
    if default_model.is_empty() {
        return (choices, Some(0));
    }
    if let Some(index) = models.iter().position(|m| m.matches_default(default_model)) {
        return (choices, Some(index));
    }
    choices.push(format!("{} (missing)", default_model_display_name(default_model)).into());
    let index = choices.len() - 1;
    (choices, Some(index))
}

fn scan_selection(previous: Option<&str>, models: &[LocalModel]) -> ScanSelection {
    if models.is_empty() {
        return ScanSelection::Clear;
    }
    if previous.is_some_and(|path| models.iter().any(|m| m.path == path)) {
        return ScanSelection::Keep;
    }
    models
        .iter()
        .find(|m| m.is_active)
        .map(|m| ScanSelection::Fallback(m.path.clone()))
        .unwrap_or(ScanSelection::Clear)
}

impl LlamaManagerApp {
    pub fn active_model_path(&self, cx: &App) -> Option<String> {
        if let Some(path) = &self.selected_model_path
            && self.local_models.iter().any(|m| &m.path == path)
        {
            return Some(path.clone());
        }
        let default_model = &self.app_settings.default_model;
        if !default_model.is_empty()
            && let Some(m) = self
                .local_models
                .iter()
                .find(|m| m.matches_default(default_model))
        {
            return Some(m.path.clone());
        }
        let selected_name = self.model_select.read(cx).selected_value().cloned();
        if let Some(name) = selected_name
            && let Some(m) = self.local_models.iter().find(|m| m.filename == name)
        {
            return Some(m.path.clone());
        }
        self.local_models.first().map(|m| m.path.clone())
    }

    pub fn selected_model(&self) -> Option<&LocalModel> {
        let path = self.selected_model_path.as_ref()?;
        self.local_models.iter().find(|m| &m.path == path)
    }

    pub fn instance(&self, id: u64) -> Option<&instance::ServerInstance> {
        self.instances.iter().find(|i| i.id == id)
    }

    pub fn instance_mut(&mut self, id: u64) -> Option<&mut instance::ServerInstance> {
        self.instances.iter_mut().find(|i| i.id == id)
    }

    pub fn selected(&self) -> Option<&instance::ServerInstance> {
        self.selected_instance.and_then(|id| self.instance(id))
    }

    pub fn selected_mut(&mut self) -> Option<&mut instance::ServerInstance> {
        self.selected_instance
            .and_then(move |id| self.instance_mut(id))
    }

    pub fn used_ports(&self) -> Vec<u16> {
        self.instances.iter().map(|i| i.port).collect()
    }

    pub fn launcher_profile(&self, cx: &App) -> instance::Profile {
        instance::Profile::from_label(
            self.profile_select
                .read(cx)
                .selected_value()
                .map(|s| s.as_str())
                .unwrap_or("Default"),
        )
    }

    /// Chooses the GPU for a new instance. `None` means the backend default
    /// (single-GPU machines never pass `--device`).
    pub fn pick_gpu(&self) -> Option<usize> {
        if self.gpu_devices.len() <= 1 {
            return None;
        }
        self.gpu_devices
            .iter()
            .enumerate()
            .max_by_key(|(_, device)| device.free_bytes)
            .map(|(index, _)| index)
    }

    pub fn free_vram_for(&self, gpu: Option<usize>) -> Option<u64> {
        let list_free = match gpu {
            Some(index) => self.gpu_devices.get(index).map(|d| d.free_bytes),
            None => self.gpu_devices.first().map(|d| d.free_bytes),
        };
        if self.gpu_devices.len() <= 1
            && let Some(device) = self.gpu_devices.first()
            && let Ok(live) = self.hw_live.lock()
            && let Some(used) = live.vram_used
        {
            return Some(device.total_bytes.saturating_sub(used));
        }
        list_free.or(self.hw_info.vram_bytes)
    }

    /// Pre-start preview used by the launcher chips and the GPU memory card.
    pub fn launcher_plan(&self, cx: &App) -> instance::LauncherPlan {
        let profile = self.launcher_profile(cx);
        let cfg = self.collect_server_config(cx);
        let gpu = self.pick_gpu();
        let estimate = log_parse::estimate_memory(
            self.launcher_model_size,
            self.launcher_model_params.as_ref(),
            &cfg,
        );
        let free = self.free_vram_for(gpu);
        let fits = match (estimate.total, free) {
            (Some(total), Some(free)) => Some(total <= free),
            _ => None,
        };
        instance::LauncherPlan {
            profile,
            context_size: cfg.context_size.max(1) as u32,
            kv_type: cfg.cache_type_k.clone(),
            gpu,
            port: instance::next_port_candidate(cfg.port, &self.used_ports()),
            estimate,
            free,
            fits,
        }
    }

    /// Pushes the current llama-server PIDs to the hardware sampler so PDH can
    /// attribute dedicated VRAM to this app only.
    fn sync_instance_pids(&self) {
        let pids: Vec<u32> = self
            .instances
            .iter()
            .filter_map(|i| i.runtime.pid())
            .collect();
        if let Ok(mut slot) = self.llama_pids.lock() {
            *slot = pids;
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

    /// UI-thread tick: refreshes logs, parsed memory, health phase, metrics and
    /// chart history for every instance.
    pub fn sync_instances(&mut self) -> bool {
        let mut changed = false;
        let mut pids = Vec::new();
        for inst in &mut self.instances {
            let alive = inst.runtime.poll_alive();
            if let Some(pid) = inst.runtime.pid() {
                inst.gpu_pid = pid;
                pids.push(pid);
            }
            if let Ok(store) = self.log_store.lock() {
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
                    inst.metrics = live.snapshot.clone();
                    let value = inst.metrics.predicted_tps.unwrap_or(0.0);
                    inst.history.push_back(value);
                    if inst.history.len() > 60 {
                        inst.history.pop_front();
                    }
                    changed = true;
                }
                let elapsed = inst.uptime().as_secs();
                let next = match live.health {
                    runtime_metrics::HealthState::Ready => crate::models::RuntimePhase::Ready,
                    runtime_metrics::HealthState::Loading => crate::models::RuntimePhase::Loading,
                    runtime_metrics::HealthState::Unreachable if elapsed < 12 => {
                        crate::models::RuntimePhase::Starting
                    }
                    runtime_metrics::HealthState::Unreachable if alive => {
                        crate::models::RuntimePhase::Loading
                    }
                    runtime_metrics::HealthState::Unreachable => crate::models::RuntimePhase::Error,
                };
                if next != inst.state {
                    inst.state = next;
                    changed = true;
                }
                if inst.state == crate::models::RuntimePhase::Ready && !inst.ready_logged {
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
                    crate::models::RuntimePhase::Starting
                        | crate::models::RuntimePhase::Loading
                        | crate::models::RuntimePhase::Ready
                )
            {
                inst.state = crate::models::RuntimePhase::Error;
                changed = true;
                if !inst.exit_logged {
                    inst.exit_logged = true;
                    let snippet = self
                        .log_store
                        .lock()
                        .map(|store| Self::last_meaningful_error(&store.raw_lines(inst.id)))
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
                && matches!(
                    inst.state,
                    crate::models::RuntimePhase::Starting | crate::models::RuntimePhase::Loading
                )
                && inst.uptime() >= std::time::Duration::from_secs(60)
            {
                inst.loading_warned = true;
                changed = true;
                inst.runtime.append_log(format!(
                    "[warn] {} is still loading after 60s; waiting for server health",
                    inst.short_name
                ));
            }
        }
        if let Ok(mut slot) = self.llama_pids.lock() {
            *slot = pids;
        }
        changed
    }

    pub fn spawn_ui_poller(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(1000))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    let changed = app.sync_instances();
                    let store_version = app
                        .log_store
                        .lock()
                        .map(|store| store.version())
                        .unwrap_or(app.log_store_seen);
                    let logs_changed = store_version != app.log_store_seen;
                    app.log_store_seen = store_version;
                    // Row status is part of the table snapshot, so refresh it
                    // when a server starts, loads or stops.
                    app.sync_models_table(cx);
                    if logs_changed || (changed && !app.instances.is_empty()) {
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    fn spawn_instance_poller(
        &self,
        host: String,
        port: u16,
        runtime: Arc<server_mgr::ServerRuntime>,
        live: Arc<Mutex<instance::InstanceLive>>,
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
                let health = runtime_metrics::fetch_health(&host, port);
                if health == runtime_metrics::HealthState::Ready && tick.is_multiple_of(4) {
                    let snapshot = runtime_metrics::sample(&host, port);
                    if let Ok(mut slot) = live.lock() {
                        slot.snapshot = snapshot;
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

    pub fn load_gpu_devices_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let bin_dir = release::resolve_active_bin_dir(
            &self.app_data_dir,
            &self.app_settings.active_version,
            &self.app_settings.active_backend,
        );
        self.gpu_devices_loading = true;
        cx.spawn_in(window, async move |this, cx| {
            let devices = cx
                .background_executor()
                .spawn(async move { instance::list_devices(&bin_dir) })
                .await;
            let _ = this.update_in(cx, |app, _, cx| {
                app.apply_gpu_devices(devices, cx);
            });
        })
        .detach();
    }

    fn apply_gpu_devices(&mut self, devices: Vec<instance::GpuDevice>, cx: &mut Context<Self>) {
        self.gpu_devices = devices;
        self.gpu_devices_loading = false;
        self.push_log(format!(
            "[gpu] Detected {} device(s){}",
            self.gpu_devices.len(),
            self.gpu_devices
                .first()
                .map(|d| format!(" · {}", d.name))
                .unwrap_or_default()
        ));
        cx.notify();
    }

    pub fn start_instance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.models_loading {
            self.push_log("[warn] Model scan in progress; server start waits until it finishes.");
            return;
        }
        let profile = self.launcher_profile(cx);
        let mut cfg = self.collect_server_config(cx);
        let conflicting = server_mgr::conflicting_extra_flags(&cfg);
        if !conflicting.is_empty() {
            let msg = format!(
                "Extra arguments contain flags the app manages: {}. Set them with the app's own controls instead.",
                conflicting.join(", ")
            );
            self.push_log(format!("[error] {msg}"));
            self.push_toast(ToastKind::Error, "Invalid Extra Arguments", msg, window, cx);
            cx.notify();
            return;
        }
        if models_mgr::is_projector_file(Path::new(&cfg.model_path)) {
            let msg = "Selected file is a vision projector (mmproj), not a main model. Choose a .gguf model and put the projector in Models → Vision Projector (--mmproj).";
            self.push_log(format!("[error] {msg}"));
            self.push_toast(
                ToastKind::Error,
                "Invalid Model",
                msg.to_string(),
                window,
                cx,
            );
            cx.notify();
            return;
        }
        if cfg.model_path.is_empty() {
            self.push_toast(
                ToastKind::Warning,
                "No Model Selected",
                "Choose a model before starting a server.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        // H-13: warn and require a second Start click before binding all interfaces.
        if server_mgr::is_lan_bind_host(&cfg.host) && !self.lan_start_pending {
            self.lan_start_pending = true;
            let msg = format!(
                "Host {} exposes the API on all network interfaces. Press Start again to confirm.",
                cfg.host
            );
            self.push_log(format!("[warn] {msg}"));
            self.push_toast(ToastKind::Warning, "LAN Binding", msg, window, cx);
            cx.notify();
            return;
        }
        self.lan_start_pending = false;
        let _ = profiles::save_model_config(&self.app_data_dir, Path::new(&cfg.model_path), &cfg);
        self.sync_active_profile_snapshot(&cfg);

        // Per-model config is authoritative: no launch preset or launcher
        // GPU selection overrides its context, KV cache, device, or main GPU.
        let gpu = self.pick_gpu();
        cfg.port = instance::reserve_port(&cfg.host, cfg.port, &self.used_ports());

        let model_size = self.launcher_model_size;
        let params = self.launcher_model_params.clone();
        let plan = log_parse::estimate_memory(model_size, params.as_ref(), &cfg);
        if let (Some(total), Some(free)) = (plan.total, self.free_vram_for(gpu))
            && total > free
        {
            self.push_toast(
                ToastKind::Warning,
                "VRAM Estimate Exceeds Free Memory",
                format!(
                    "Needs about {} but only {} free. The server will still start.",
                    log_parse::format_bytes(total),
                    log_parse::format_bytes(free)
                ),
                window,
                cx,
            );
        }

        let bin_dir = release::resolve_active_bin_dir(
            &self.app_data_dir,
            &self.app_settings.active_version,
            &self.app_settings.active_backend,
        );
        let id = self.next_instance_id;
        self.next_instance_id += 1;
        let runtime = Arc::new(server_mgr::ServerRuntime::new(
            self.log_store.clone(),
            log_store::InstanceSnapshot {
                id,
                name: instance::short_model_name(&cfg.model_path),
                port: cfg.port,
            },
        ));
        match runtime.start(&bin_dir, &cfg) {
            Ok(()) => {
                let pid = runtime.pid().unwrap_or(0);
                let live = Arc::new(Mutex::new(instance::InstanceLive::default()));
                let server = instance::ServerInstance::new(instance::InstanceLaunch {
                    id,
                    config: cfg.clone(),
                    profile,
                    gpu,
                    params,
                    size: model_size,
                    plan,
                    runtime: runtime.clone(),
                    gpu_pid: pid,
                    live: live.clone(),
                });
                self.push_log(format!(
                    "[runtime] Started {} on {}:{}",
                    server.short_name, cfg.host, cfg.port
                ));
                self.instances.push(server);
                self.selected_instance = Some(id);
                self.show_launcher = false;
                self.spawn_instance_poller(cfg.host.clone(), cfg.port, runtime, live);
                self.sync_instance_pids();
                self.push_toast(
                    ToastKind::Success,
                    "Server Starting",
                    format!("Loading model on port {}.", cfg.port),
                    window,
                    cx,
                );
            }
            Err(e) => {
                if let Ok(mut store) = self.log_store.lock() {
                    store.clear_instance(id);
                }
                self.push_log(format!("[error] {e}"));
                self.push_toast(ToastKind::Error, "Start Server Failed", e, window, cx);
            }
        }
        cx.notify();
    }

    pub fn stop_instance(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pos) = self.instances.iter().position(|i| i.id == id) else {
            return;
        };
        let server = self.instances.remove(pos);
        server.runtime.stop();
        self.push_log(format!(
            "[runtime] Stopped {} (port {})",
            server.short_name, server.port
        ));
        if self.selected_instance == Some(id) {
            self.selected_instance = self.instances.last().map(|i| i.id);
        }
        if self.instances.is_empty() {
            self.selected_instance = None;
            self.show_launcher = true;
        }
        self.sync_instance_pids();
        self.push_toast(
            ToastKind::Info,
            "Server Stopped",
            format!("{} stopped.", server.short_name),
            window,
            cx,
        );
        cx.notify();
    }

    pub fn stop_all_instances(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.instances.len();
        for server in self.instances.drain(..) {
            server.runtime.stop();
        }
        self.selected_instance = None;
        self.show_launcher = true;
        self.sync_instance_pids();
        if count > 0 {
            self.push_log(format!("[runtime] Stopped {count} server(s)"));
            self.push_toast(
                ToastKind::Info,
                "All Servers Stopped",
                format!("Stopped {count} server(s)."),
                window,
                cx,
            );
        }
        cx.notify();
    }

    pub fn send_test_request(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(server) = self.instance(id) else {
            return;
        };
        let host = server.host.clone();
        let port = server.port;
        if let Some(server) = self.instance_mut(id) {
            server.test_pending = true;
            server
                .runtime
                .append_log("[runtime] Sending test request".into());
        }
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { runtime_metrics::test_request(&host, port) })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                if let Some(server) = app.instance_mut(id) {
                    server.test_pending = false;
                    match &result {
                        Ok(text) => server
                            .runtime
                            .append_log(format!("[runtime] Test response: {text}")),
                        Err(error) => server
                            .runtime
                            .append_log(format!("[error] Test request failed: {error}")),
                    }
                }
                match result {
                    Ok(text) => app.push_toast(
                        ToastKind::Success,
                        "Test Request OK",
                        format!("Model replied: {text}"),
                        window,
                        cx,
                    ),
                    Err(error) => {
                        app.push_toast(ToastKind::Error, "Test Request Failed", error, window, cx)
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn refresh_models_from_disk_async(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        completion: ModelsScanCompletion,
    ) {
        self.models_version = self.models_version.wrapping_add(1);
        self.models_scan_generation = self.models_scan_generation.wrapping_add(1);
        let generation = self.models_scan_generation;
        self.models_loading = true;
        cx.notify();

        let models_dir = PathBuf::from(&self.app_settings.models_dir);
        let app_data_dir = self.app_data_dir.clone();
        cx.spawn_in(window, async move |this, cx| {
            let disk_models = cx
                .background_executor()
                .spawn(async move { models_mgr::list_local_models(&models_dir, &app_data_dir) })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                if app.models_scan_generation != generation {
                    return;
                }
                app.models_loading = false;
                let default_model = app.app_settings.default_model.clone();
                let selected_path = app.selected_model_path.clone();
                app.local_models =
                    build_local_models(disk_models, &default_model, selected_path.as_deref());
                app.sync_models_table(cx);
                app.sync_select_models(window, cx);
                let selection = scan_selection(selected_path.as_deref(), &app.local_models);
                let reload = match selection {
                    ScanSelection::Keep => false,
                    ScanSelection::Fallback(path) => {
                        app.selected_model_path = Some(path);
                        app.loaded_config_snapshot = None;
                        true
                    }
                    ScanSelection::Clear => {
                        app.selected_model_path = None;
                        app.loaded_config_snapshot = None;
                        false
                    }
                };
                match completion {
                    ModelsScanCompletion::KeepSelection => {
                        if reload {
                            app.load_active_model_config(window, cx);
                        }
                    }
                    ModelsScanCompletion::LoadActiveConfig => {
                        app.load_active_model_config(window, cx);
                    }
                    ModelsScanCompletion::SelectActiveAndLoad => {
                        if let Some(active) = app
                            .local_models
                            .iter()
                            .find(|m| m.is_active)
                            .map(|m| m.path.clone())
                        {
                            app.select_model_by_path(&active, window, cx);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn sync_select_models(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let names: Vec<SharedString> = if self.local_models.is_empty() {
            vec!["No models installed".into()]
        } else {
            self.local_models
                .iter()
                .map(|m| m.filename.clone())
                .collect()
        };
        let active_idx = self
            .local_models
            .iter()
            .position(|m| m.is_active)
            .unwrap_or(0);
        let (default_choices, default_idx) =
            default_model_select_choices(&self.local_models, &self.app_settings.default_model);

        self.model_select.update(cx, |sel, cx| {
            sel.set_items(SearchableVec::new(names.clone()), window, cx);
            sel.set_selected_index(Some(IndexPath::default().row(active_idx)), window, cx);
        });
        self.default_model_select.update(cx, |sel, cx| {
            sel.set_items(SearchableVec::new(default_choices), window, cx);
            sel.set_selected_index(
                default_idx.map(|index| IndexPath::default().row(index)),
                window,
                cx,
            );
        });
    }

    fn apply_installed_versions(&mut self, versions: &[release::InstalledVersionInfo]) {
        self.backend_installed = !versions.is_empty();
        self.installed_versions = versions
            .iter()
            .map(|v| InstalledVersion {
                id: v.id.clone(),
                version: v.tag.clone().into(),
                variant: v.variant.clone(),
                backend: v.variant_name.clone().into(),
                path: v.executable_path.clone().into(),
                active: v.is_active,
            })
            .collect();
        self.sync_release_installed_flags(versions);
    }

    pub fn refresh_versions(&mut self) {
        if let Ok(outcome) = release::reconcile_releases(
            &self.app_data_dir,
            &self.bootstrap_dir,
            &mut self.app_settings,
            release::ReconcileRequest::Refresh,
        ) {
            self.apply_installed_versions(&outcome.installed);
        }
    }

    pub fn activate_version(&mut self, id: &str) -> bool {
        match release::reconcile_releases(
            &self.app_data_dir,
            &self.bootstrap_dir,
            &mut self.app_settings,
            release::ReconcileRequest::Activate { id },
        ) {
            Ok(outcome) => {
                self.apply_installed_versions(&outcome.installed);
                self.push_log(format!("[release] Active backend set to {id}"));
                true
            }
            Err(e) => {
                self.push_log(format!("[error] Failed to save active backend {id}: {e}"));
                false
            }
        }
    }

    fn repair_active_pointer(&mut self) -> Vec<String> {
        match release::reconcile_releases(
            &self.app_data_dir,
            &self.bootstrap_dir,
            &mut self.app_settings,
            release::ReconcileRequest::Repair {
                recommended: &self.hw_info.recommended_backend,
                os: std::env::consts::OS,
            },
        ) {
            Ok(outcome) => {
                self.apply_installed_versions(&outcome.installed);
                outcome.log_lines
            }
            Err(e) => {
                self.refresh_versions();
                vec![format!(
                    "[error] Failed to save repaired backend settings: {e}"
                )]
            }
        }
    }

    pub fn collect_server_config(&self, cx: &App) -> ServerConfig {
        let mut cfg = ServerConfig {
            model_path: self.active_model_path(cx).unwrap_or_default(),
            models_dir: self.models_dir_input.read(cx).value().to_string(),
            execution_mode: match self.exec_mode {
                ExecMode::GpuOnly => "gpu",
                ExecMode::CpuOnly => "cpu",
                ExecMode::Custom => "custom",
            }
            .to_string(),
            host: self.host_input.read(cx).value().to_string(),
            port: self
                .port_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(8080),
            gpu_layers: self.gpu_layers as i32,
            threads: self.cpu_threads as i32,
            context_size: self
                .context_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(4096),
            max_predict: self
                .max_predict_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(-1),
            flash_attention: self.flash_attention,
            router_mode: self.router_mode,
            extra_args: self.extra_args_input.read(cx).value().to_string(),
            temperature: self
                .temp_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0.7),
            top_p: self
                .top_p_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0.9),
            top_k: self
                .top_k_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(40),
            min_p: self
                .min_p_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0.05),
            typical_p: self
                .typical_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(1.0),
            repeat_penalty: self
                .repeat_penalty_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(1.1),
            repeat_last_n: self
                .repeat_last_n_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(64),
            presence_penalty: self
                .presence_penalty_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0.0),
            frequency_penalty: self
                .frequency_penalty_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0.0),
            seed: self
                .seed_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(-1),
            batch_size: self
                .batch_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(512),
            micro_batch_size: self
                .micro_batch_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(512),
            cache_type_k: match self.cache_k_select.read(cx).selected_value() {
                Some(v) if v.starts_with("q8_0") => "q8_0",
                Some(v) if v.starts_with("q4_0") => "q4_0",
                _ => "f16",
            }
            .to_string(),
            cache_type_v: match self.cache_v_select.read(cx).selected_value() {
                Some(v) if v.starts_with("q8_0") => "q8_0",
                Some(v) if v.starts_with("q4_0") => "q4_0",
                _ => "f16",
            }
            .to_string(),
            mlock: self.mlock,
            no_mmap: self.no_mmap,
            parallel_slots: self
                .parallel_slots_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(1),
            cont_batching: self.cont_batching,
            threads_http: self
                .threads_http_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0),
            threads_batch: self
                .threads_batch_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0),
            embedding: self.enable_embedding,
            metrics: true,
            main_gpu: self
                .main_gpu_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0),
            split_mode: self
                .split_mode_select
                .read(cx)
                .selected_value()
                .map(|s| s.to_string())
                .unwrap_or_else(|| "none".into()),
            rope_scaling: self
                .rope_scaling_select
                .read(cx)
                .selected_value()
                .map(|s| s.to_string())
                .unwrap_or_else(|| "none".into()),
            rope_scale: self
                .rope_scale_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(1.0),
            rope_freq_base: self
                .rope_freq_base_input
                .read(cx)
                .value()
                .trim()
                .parse()
                .unwrap_or(0.0),
            mmproj_path: self.mmproj_input.read(cx).value().to_string(),
            draft_model_path: self.draft_model_input.read(cx).value().to_string(),
            enable_jinja: self.enable_jinja,
            reasoning_format: match self.reasoning_format_select.read(cx).selected_value() {
                Some(v) if v.contains("Legacy") => "deepseek-legacy",
                Some(v) if v.contains("DeepSeek") => "deepseek",
                _ => "none",
            }
            .to_string(),
            reasoning_effort: match self.reasoning_effort_select.read(cx).selected_value() {
                Some(v) if v.eq_ignore_ascii_case("low") => "low",
                Some(v) if v.eq_ignore_ascii_case("medium") => "medium",
                Some(v) if v.eq_ignore_ascii_case("high") => "high",
                Some(v) if v.eq_ignore_ascii_case("max") => "max",
                Some(v) if v.eq_ignore_ascii_case("off") => "off",
                _ => "auto",
            }
            .to_string(),
            ..Default::default()
        };

        // Fields without UI controls keep their loaded values instead of
        // being reset to defaults on every save.
        if let Some(snapshot) = &self.loaded_config_snapshot
            && snapshot.model_path == cfg.model_path
        {
            cfg.draft_spec_type = snapshot.draft_spec_type.clone();
            cfg.draft_max_tokens = snapshot.draft_max_tokens;
            cfg.draft_gpu_layers = snapshot.draft_gpu_layers;
            cfg.lora_adapters = snapshot.lora_adapters.clone();
            cfg.device = snapshot.device.clone();
        }
        cfg
    }

    pub fn apply_server_config_to_ui(
        &mut self,
        cfg: &ServerConfig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.exec_mode = match cfg.execution_mode.as_str() {
            "cpu" => ExecMode::CpuOnly,
            "custom" => ExecMode::Custom,
            _ => ExecMode::GpuOnly,
        };
        self.gpu_layers = cfg.gpu_layers.clamp(0, server_mgr::GPU_LAYERS_MAX) as u32;
        let threads_max = self.hw_info.threads.max(1) as u32;
        let threads_val = if cfg.threads > 0 {
            cfg.threads as u32
        } else {
            self.hw_info.cores.max(1) as u32
        }
        .min(threads_max);
        self.cpu_threads = threads_val;
        self.ngl_slider
            .update(cx, |s, cx| s.set_value(self.gpu_layers as f32, window, cx));
        self.threads_slider
            .update(cx, |s, cx| s.set_value(threads_val as f32, window, cx));

        self.flash_attention = cfg.flash_attention;
        self.router_mode = cfg.router_mode;
        self.mlock = cfg.mlock;
        self.no_mmap = cfg.no_mmap;
        self.cont_batching = cfg.cont_batching;
        self.enable_embedding = cfg.embedding;
        self.enable_metrics = true;
        self.enable_jinja = cfg.enable_jinja;

        self.host_input
            .update(cx, |i, cx| i.set_value(cfg.host.clone(), window, cx));
        self.port_input
            .update(cx, |i, cx| i.set_value(cfg.port.to_string(), window, cx));
        self.context_input.update(cx, |i, cx| {
            i.set_value(cfg.context_size.to_string(), window, cx)
        });
        self.sync_ctx_slider(window, cx);
        self.max_predict_input.update(cx, |i, cx| {
            i.set_value(cfg.max_predict.to_string(), window, cx)
        });
        self.temp_input.update(cx, |i, cx| {
            i.set_value(format!("{:.2}", cfg.temperature), window, cx)
        });
        self.top_p_input.update(cx, |i, cx| {
            i.set_value(format!("{:.2}", cfg.top_p), window, cx)
        });
        self.top_k_input
            .update(cx, |i, cx| i.set_value(cfg.top_k.to_string(), window, cx));
        self.min_p_input.update(cx, |i, cx| {
            i.set_value(format!("{:.2}", cfg.min_p), window, cx)
        });
        self.typical_input.update(cx, |i, cx| {
            i.set_value(format!("{:.2}", cfg.typical_p), window, cx)
        });
        self.repeat_penalty_input.update(cx, |i, cx| {
            i.set_value(format!("{:.2}", cfg.repeat_penalty), window, cx)
        });
        self.repeat_last_n_input.update(cx, |i, cx| {
            i.set_value(cfg.repeat_last_n.to_string(), window, cx)
        });
        self.presence_penalty_input.update(cx, |i, cx| {
            i.set_value(format!("{:.2}", cfg.presence_penalty), window, cx)
        });
        self.frequency_penalty_input.update(cx, |i, cx| {
            i.set_value(format!("{:.2}", cfg.frequency_penalty), window, cx)
        });
        self.seed_input
            .update(cx, |i, cx| i.set_value(cfg.seed.to_string(), window, cx));
        self.batch_input.update(cx, |i, cx| {
            i.set_value(cfg.batch_size.to_string(), window, cx)
        });
        self.micro_batch_input.update(cx, |i, cx| {
            i.set_value(cfg.micro_batch_size.to_string(), window, cx)
        });
        self.parallel_slots_input.update(cx, |i, cx| {
            i.set_value(cfg.parallel_slots.to_string(), window, cx)
        });
        self.threads_http_input.update(cx, |i, cx| {
            i.set_value(cfg.threads_http.to_string(), window, cx)
        });
        self.threads_batch_input.update(cx, |i, cx| {
            i.set_value(cfg.threads_batch.to_string(), window, cx)
        });
        self.rope_scale_input.update(cx, |i, cx| {
            i.set_value(format!("{:.2}", cfg.rope_scale), window, cx)
        });
        self.rope_freq_base_input.update(cx, |i, cx| {
            i.set_value(format!("{:.0}", cfg.rope_freq_base), window, cx)
        });
        self.main_gpu_input.update(cx, |i, cx| {
            i.set_value(cfg.main_gpu.to_string(), window, cx)
        });
        self.extra_args_input
            .update(cx, |i, cx| i.set_value(cfg.extra_args.clone(), window, cx));
        self.mmproj_input
            .update(cx, |i, cx| i.set_value(cfg.mmproj_path.clone(), window, cx));
        self.draft_model_input.update(cx, |i, cx| {
            i.set_value(cfg.draft_model_path.clone(), window, cx)
        });

        let kv_row = |s: &str| match s {
            "q8_0" => 1,
            "q4_0" => 2,
            _ => 0,
        };
        self.cache_k_select.update(cx, |sel, cx| {
            sel.set_selected_index(
                Some(IndexPath::default().row(kv_row(&cfg.cache_type_k))),
                window,
                cx,
            )
        });
        self.cache_v_select.update(cx, |sel, cx| {
            sel.set_selected_index(
                Some(IndexPath::default().row(kv_row(&cfg.cache_type_v))),
                window,
                cx,
            )
        });
        let split_row = match cfg.split_mode.as_str() {
            "layer" => 1,
            "row" => 2,
            _ => 0,
        };
        self.split_mode_select.update(cx, |sel, cx| {
            sel.set_selected_index(Some(IndexPath::default().row(split_row)), window, cx)
        });
        let rope_row = match cfg.rope_scaling.as_str() {
            "linear" => 1,
            "yarn" => 2,
            _ => 0,
        };
        self.rope_scaling_select.update(cx, |sel, cx| {
            sel.set_selected_index(Some(IndexPath::default().row(rope_row)), window, cx)
        });
        let rf_row = match cfg.reasoning_format.as_str() {
            "deepseek-legacy" => 1,
            "deepseek" => 2,
            _ => 0,
        };
        self.reasoning_format_select.update(cx, |sel, cx| {
            sel.set_selected_index(Some(IndexPath::default().row(rf_row)), window, cx)
        });
        let re_row = match cfg.reasoning_effort.as_str() {
            "off" => 1,
            "low" => 2,
            "medium" => 3,
            "high" => 4,
            "max" => 5,
            _ => 0,
        };
        self.reasoning_effort_select.update(cx, |sel, cx| {
            sel.set_selected_index(Some(IndexPath::default().row(re_row)), window, cx)
        });
    }

    pub fn load_active_model_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(model_path) = self.active_model_path(cx) else {
            return;
        };
        self.model_config_generation = self.model_config_generation.wrapping_add(1);
        let generation = self.model_config_generation;
        self.loaded_config_snapshot = None;
        let sync_set = profiles::load_model_profiles(&self.app_data_dir, Path::new(&model_path));
        self.model_profiles = Some(sync_set);
        let app_data_dir = self.app_data_dir.clone();
        let cores = self.hw_info.cores;
        let bg_path = model_path.clone();
        cx.spawn_in(window, async move |this, cx| {
            let (set, cfg, size, params) = cx
                .background_executor()
                .spawn(async move {
                    let set = profiles::load_model_profiles(&app_data_dir, Path::new(&bg_path));
                    let mut cfg = set.active_config();
                    cfg.model_path = bg_path.clone();
                    if cfg.threads <= 0 {
                        cfg.threads = cores.max(1) as i32;
                    }
                    let size = std::fs::metadata(&bg_path).ok().map(|m| m.len());
                    let params = gguf_parser::extract_model_parameters(Path::new(&bg_path)).ok();
                    (set, cfg, size, params)
                })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                if app.model_config_generation != generation {
                    return;
                }
                app.launcher_model_size = size;
                app.launcher_model_params = params;
                let profile_name = set.active_profile().name.clone();
                app.model_profiles = Some(set);
                app.loaded_config_snapshot = Some(cfg.clone());
                app.apply_server_config_to_ui(&cfg, window, cx);
                app.selected_model_path = Some(model_path.clone());
                app.loaded_config_snapshot = Some(app.collect_server_config(cx));
                app.push_log(format!(
                    "[config] Loaded profile {} for {}",
                    profile_name,
                    Path::new(&model_path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(&model_path)
                ));
                cx.notify();
            });
        })
        .detach();
    }

    /// Selects a model by stable path identity, loads its saved config into
    /// the shared form fields, and refreshes the dirty snapshot. Switching
    /// away while dirty is refused so edits are never discarded silently.
    pub fn select_model_by_path(
        &mut self,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(idx) = self.local_models.iter().position(|m| m.path == path) else {
            return;
        };
        if self.is_config_dirty(cx) {
            self.push_toast(
                ToastKind::Warning,
                "Unsaved Changes",
                "Save or Reset the current model settings before switching models.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        for (i, item) in self.local_models.iter_mut().enumerate() {
            item.is_active = i == idx;
        }
        self.selected_model_path = Some(path.to_string());
        self.model_select.update(cx, |sel, cx| {
            sel.set_selected_index(Some(IndexPath::default().row(idx)), window, cx);
        });
        self.load_active_model_config(window, cx);
        cx.notify();
    }

    /// Deep link used by Overview and the catalog Configure action: open the
    /// unified Models page with the settings panel showing `path`.
    pub fn open_model_settings(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.select_model_by_path(path, window, cx);
        if self.selected_model_path.as_deref() == Some(path) {
            self.active_tab = Tab::Models;
        }
        cx.notify();
    }

    pub fn is_config_dirty(&self, cx: &App) -> bool {
        match &self.loaded_config_snapshot {
            Some(snapshot) => self.collect_server_config(cx) != *snapshot,
            None => false,
        }
    }

    pub fn reset_model_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(snapshot) = self.loaded_config_snapshot.clone() {
            self.apply_server_config_to_ui(&snapshot, window, cx);
        }
        cx.notify();
    }

    /// Running state of one model, derived from live instances by path.
    pub fn model_status_label(&self, path: &str) -> String {
        let matching: Vec<&instance::ServerInstance> = self
            .instances
            .iter()
            .filter(|i| i.model_path == path)
            .collect();
        if matching.is_empty() {
            return "Stopped".into();
        }
        if matching.iter().all(|i| !i.is_ready()) {
            return "Loading".into();
        }
        if matching.len() == 1 {
            "Running".into()
        } else {
            format!("Running ({})", matching.len())
        }
    }

    pub fn delete_model_by_path(
        &mut self,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.instances.iter().any(|i| i.model_path == path) {
            self.push_toast(
                ToastKind::Warning,
                "Server Running",
                "Stop the running server for this model before deleting it.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        let Some(model) = self.local_models.iter().find(|m| m.path == path).cloned() else {
            return;
        };
        match models_mgr::delete_model(
            &self.app_data_dir,
            Path::new(&model.path),
            model.is_external,
        ) {
            Ok(()) => {
                self.push_toast(
                    ToastKind::Success,
                    "Model Removed",
                    format!("Removed {}", model.filename),
                    window,
                    cx,
                );
                self.push_log(format!("[models] Removed {}", model.path));
                let was_selected = self.selected_model_path.as_deref() == Some(path);
                if was_selected {
                    self.selected_model_path = None;
                    self.loaded_config_snapshot = None;
                    self.model_profiles = None;
                    self.model_config_generation = self.model_config_generation.wrapping_add(1);
                }
                self.local_models.retain(|m| m.path != path);
                self.sync_models_table(cx);
                let completion = if was_selected {
                    ModelsScanCompletion::SelectActiveAndLoad
                } else {
                    ModelsScanCompletion::KeepSelection
                };
                self.refresh_models_from_disk_async(window, cx, completion);
            }
            Err(e) => {
                self.push_log(format!("[error] Delete model {} failed: {e}", model.path));
                self.push_toast(ToastKind::Error, "Delete Failed", e, window, cx);
            }
        }
        cx.notify();
    }

    /// Asks for confirmation before deleting a model file (or unlinking an
    /// external registration). Deletion itself happens in
    /// `delete_model_by_path`, which checks the `Result`.
    pub fn confirm_delete_model(
        &mut self,
        path: &str,
        filename: &str,
        is_external: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.instances.iter().any(|i| i.model_path == path) {
            self.push_toast(
                ToastKind::Warning,
                "Server Running",
                "Stop the running server for this model before deleting it.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        let weak = cx.weak_entity();
        let dialog_path = path.to_string();
        let description = if is_external {
            format!(
                "Unlink the registration for {filename}? The external file itself will not be deleted."
            )
        } else {
            format!("Delete {filename} from disk? This cannot be undone.")
        };
        // The library pins dialogs at margin_top (default: a tenth of
        // the viewport height below the top edge). Offset by half the
        // spare height so the alert lands at the window center instead.
        let margin_top = px(((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak = weak.clone();
            let dialog_path = dialog_path.clone();
            alert
                .margin_top(margin_top)
                .title("Delete model")
                .description(description.clone())
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new()
                                .trigger(|button| button.cursor_pointer().label("Cancel")),
                        )
                        .child(
                            DialogAction::new().child(
                                Button::new("model-delete-confirm")
                                    .label("Delete")
                                    .cursor_pointer()
                                    .with_variant(ButtonVariant::Danger),
                            ),
                        ),
                )
                .on_ok(move |_, window, cx| {
                    if let Some(entity) = weak.upgrade() {
                        entity.update(cx, |this, cx| {
                            this.delete_model_by_path(&dialog_path, window, cx);
                        });
                    }
                    true
                })
        });
    }

    fn sync_active_profile_snapshot(&mut self, cfg: &ServerConfig) {
        if let Some(set) = &mut self.model_profiles {
            set.set_active_config(cfg);
        }
    }

    fn persist_model_profiles(&self, set: &profiles::ModelProfiles) -> Result<(), String> {
        let path = self
            .selected_model_path
            .clone()
            .ok_or_else(|| "No model selected.".to_string())?;
        profiles::save_model_profiles(&self.app_data_dir, Path::new(&path), set)
    }

    fn active_profile_config_for_form(&self, set: &profiles::ModelProfiles) -> ServerConfig {
        let mut cfg = set.active_config();
        if let Some(path) = &self.selected_model_path {
            cfg.model_path = path.clone();
        }
        cfg
    }

    pub fn switch_model_profile(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(current) = self.model_profiles.clone() else {
            return;
        };
        if current.active_id == id {
            return;
        }
        if self.is_config_dirty(cx) {
            self.push_toast(
                ToastKind::Warning,
                "Unsaved Changes",
                "Save or Reset the current model settings before switching profiles.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        let mut set = current;
        if let Err(e) = profiles::set_active_profile(&mut set, id) {
            self.push_toast(ToastKind::Error, "Switch Profile Failed", e, window, cx);
            return;
        }
        if let Err(e) = self.persist_model_profiles(&set) {
            self.push_toast(ToastKind::Error, "Switch Profile Failed", e, window, cx);
            return;
        }
        let profile_name = set.active_profile().name.clone();
        let cfg = self.active_profile_config_for_form(&set);
        self.model_profiles = Some(set);
        self.apply_server_config_to_ui(&cfg, window, cx);
        self.loaded_config_snapshot = Some(cfg.clone());
        self.loaded_config_snapshot = Some(self.collect_server_config(cx));
        if let Some(file) = self.selected_model().map(|m| m.filename.to_string()) {
            self.push_log(format!("[config] Loaded profile {profile_name} for {file}"));
        }
        cx.notify();
    }

    pub fn create_model_profile(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(current) = self.model_profiles.clone() else {
            self.push_toast(
                ToastKind::Warning,
                "No Profile Loaded",
                "Select a model before creating a profile.",
                window,
                cx,
            );
            return false;
        };
        let cfg = self.collect_server_config(cx);
        let mut set = current;
        let created = match profiles::create_profile(&mut set, name, cfg.clone()) {
            Ok(profile) => profile,
            Err(e) => {
                self.push_toast(ToastKind::Error, "Invalid Profile Name", e, window, cx);
                return false;
            }
        };
        if let Err(e) = self.persist_model_profiles(&set) {
            self.push_toast(ToastKind::Error, "Profile Save Failed", e, window, cx);
            return false;
        }
        self.model_profiles = Some(set);
        self.loaded_config_snapshot = Some(cfg);
        self.push_log(format!("[config] Created profile {}", created.name));
        self.push_toast(
            ToastKind::Success,
            "Profile Created",
            format!("Profile {} is now active.", created.name),
            window,
            cx,
        );
        cx.notify();
        true
    }

    pub fn rename_model_profile(
        &mut self,
        id: &str,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(current) = self.model_profiles.clone() else {
            return false;
        };
        let mut set = current;
        if let Err(e) = profiles::rename_profile(&mut set, id, name) {
            self.push_toast(ToastKind::Error, "Invalid Profile Name", e, window, cx);
            return false;
        }
        if let Err(e) = self.persist_model_profiles(&set) {
            self.push_toast(ToastKind::Error, "Profile Save Failed", e, window, cx);
            return false;
        }
        self.model_profiles = Some(set);
        cx.notify();
        true
    }

    pub fn delete_model_profile(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(current) = self.model_profiles.clone() else {
            return;
        };
        let was_active = current.active_id == id;
        if was_active && self.is_config_dirty(cx) {
            self.push_toast(
                ToastKind::Warning,
                "Unsaved Changes",
                "Save or Reset the current model settings before deleting the active profile.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        let mut set = current;
        if let Err(e) = profiles::delete_profile(&mut set, id) {
            self.push_toast(ToastKind::Error, "Delete Profile Failed", e, window, cx);
            return;
        }
        if let Err(e) = self.persist_model_profiles(&set) {
            self.push_toast(ToastKind::Error, "Delete Profile Failed", e, window, cx);
            return;
        }
        self.model_profiles = Some(set);
        if was_active {
            let set = self.model_profiles.as_ref().unwrap();
            let cfg = self.active_profile_config_for_form(set);
            self.apply_server_config_to_ui(&cfg, window, cx);
            self.loaded_config_snapshot = Some(cfg.clone());
            self.loaded_config_snapshot = Some(self.collect_server_config(cx));
        }
        self.push_log("[config] Deleted profile");
        cx.notify();
    }

    pub fn confirm_delete_model_profile(
        &mut self,
        id: &str,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_active = self
            .model_profiles
            .as_ref()
            .is_some_and(|set| set.active_id == id);
        if is_active && self.is_config_dirty(cx) {
            self.push_toast(
                ToastKind::Warning,
                "Unsaved Changes",
                "Save or Reset the current model settings before deleting the active profile.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        let weak = cx.weak_entity();
        let dialog_id = id.to_string();
        let description = format!("Delete profile {name}? This cannot be undone.");
        let margin_top = px(((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak = weak.clone();
            let dialog_id = dialog_id.clone();
            alert
                .margin_top(margin_top)
                .title("Delete profile")
                .description(description.clone())
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new()
                                .trigger(|button| button.cursor_pointer().label("Cancel")),
                        )
                        .child(
                            DialogAction::new().child(
                                Button::new("profile-delete-confirm")
                                    .label("Delete")
                                    .cursor_pointer()
                                    .with_variant(ButtonVariant::Danger),
                            ),
                        ),
                )
                .on_ok(move |_, window, cx| {
                    if let Some(entity) = weak.upgrade() {
                        entity.update(cx, |this, cx| {
                            this.delete_model_profile(&dialog_id, window, cx);
                        });
                    }
                    true
                })
        });
    }

    pub fn open_create_profile_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_profiles.is_none() {
            self.push_toast(
                ToastKind::Warning,
                "No Profile Loaded",
                "Select a model before creating a profile.",
                window,
                cx,
            );
            return;
        }
        self.profile_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        let weak = cx.weak_entity();
        let input = self.profile_name_input.clone();
        window.open_dialog(cx, move |dialog, window, cx| {
            let weak = weak.clone();
            let input = input.clone();
            dialog
                .margin_top(px(
                    ((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.)
                ))
                .close_button(false)
                .title("Save as new profile")
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h_0()
                        .child(DialogClose::new().trigger(|button| {
                            button
                                .cursor_pointer()
                                .small()
                                .ghost()
                                .icon(gpui_kit::assets::IconName::Close)
                                .absolute()
                                .top(px(-52.))
                                .right(px(-10.))
                        })),
                )
                .child(crate::ui::clean_input(&input, window, cx))
                .footer(
                    DialogFooter::new().child(
                        DialogAction::new().child(
                            Button::new("profile-create-ok")
                                .cursor_pointer()
                                .label("Create profile"),
                        ),
                    ),
                )
                .on_ok(move |_, window, cx| {
                    let name = input.read(cx).value().to_string();
                    match weak.upgrade() {
                        Some(entity) => entity
                            .update(cx, |this, cx| this.create_model_profile(&name, window, cx)),
                        None => false,
                    }
                })
        });
    }

    pub fn open_rename_profile_dialog(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(current_name) = self
            .model_profiles
            .as_ref()
            .and_then(|set| set.profiles.iter().find(|p| p.id == id))
            .map(|p| p.name.clone())
        else {
            return;
        };
        self.profile_name_input
            .update(cx, |input, cx| input.set_value(current_name, window, cx));
        let weak = cx.weak_entity();
        let input = self.profile_name_input.clone();
        let target_id = id.to_string();
        window.open_dialog(cx, move |dialog, window, cx| {
            let weak = weak.clone();
            let input = input.clone();
            let target_id = target_id.clone();
            dialog
                .margin_top(px(
                    ((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.)
                ))
                .close_button(false)
                .title("Rename profile")
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h_0()
                        .child(DialogClose::new().trigger(|button| {
                            button
                                .cursor_pointer()
                                .small()
                                .ghost()
                                .icon(gpui_kit::assets::IconName::Close)
                                .absolute()
                                .top(px(-52.))
                                .right(px(-10.))
                        })),
                )
                .child(crate::ui::clean_input(&input, window, cx))
                .footer(
                    DialogFooter::new().child(
                        DialogAction::new().child(
                            Button::new("profile-rename-ok")
                                .cursor_pointer()
                                .label("Rename"),
                        ),
                    ),
                )
                .on_ok(move |_, window, cx| {
                    let name = input.read(cx).value().to_string();
                    match weak.upgrade() {
                        Some(entity) => entity.update(cx, |this, cx| {
                            this.rename_model_profile(&target_id, &name, window, cx)
                        }),
                        None => false,
                    }
                })
        });
    }

    pub fn save_current_model_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cfg = self.collect_server_config(cx);
        if cfg.model_path.is_empty() {
            self.push_log("[warn] No model selected; configuration not written to disk.");
            cx.notify();
            return;
        }
        match profiles::save_model_config(&self.app_data_dir, Path::new(&cfg.model_path), &cfg) {
            Ok(()) => {
                self.sync_active_profile_snapshot(&cfg);
                self.loaded_config_snapshot = Some(cfg.clone());
                let name = Path::new(&cfg.model_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("model")
                    .to_string();
                self.push_log(format!("[config] Saved {}", cfg.model_path));
                self.push_toast(
                    ToastKind::Success,
                    "Settings Saved",
                    format!("Saved settings for {name}."),
                    window,
                    cx,
                );
            }
            Err(e) => {
                self.push_log(format!("[error] Save config failed: {e}"));
                self.push_toast(ToastKind::Error, "Save Failed", e, window, cx);
            }
        }
        cx.notify();
    }

    pub fn detect_hardware_async(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let hw = cx
                .background_executor()
                .spawn(async move { hardware::detect_hardware() })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.hw_info = hw.clone();
                if app.app_settings.active_version.is_empty() {
                    app.app_settings.active_backend = hw.recommended_backend.clone();
                }
                app.refresh_versions();
                app.push_log(format!(
                    "[hw] Detected {} · {} ({})",
                    hw.platform_display, hw.gpu_name, hw.vram
                ));
                cx.notify();
            });
        })
        .detach();
    }

    /// True when the given installed backend directory is the one the running
    /// server was launched from.
    fn is_backend_in_use(&self, target_dir: &Path) -> bool {
        if let Some(bin_dir) = self
            .instances
            .iter()
            .find_map(|i| i.runtime.running_bin_dir())
        {
            return same_dir(&bin_dir, target_dir);
        }
        if !self.instances.is_empty() {
            let resolved = release::resolve_active_bin_dir(
                &self.app_data_dir,
                &self.app_settings.active_version,
                &self.app_settings.active_backend,
            );
            return same_dir(&resolved, target_dir);
        }
        false
    }

    fn sync_release_installed_flags(&mut self, installed: &[release::InstalledVersionInfo]) {
        for entry in &mut self.releases {
            entry.installed =
                release::is_release_installed(installed, &entry.tag, &entry.selected_variant);
        }
    }

    /// Uninstalls one backend, stopping the server first when it is running
    /// from that directory, and reports the real result to the user.
    pub fn uninstall_backend_version(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let target_dir = self.app_data_dir.join("backends").join(id);
        if self.is_backend_in_use(&target_dir) {
            self.push_log(format!(
                "[release] Stopping server before uninstalling {id}"
            ));
            self.stop_all_instances(window, cx);
        }

        match release::uninstall_version(&self.app_data_dir, id) {
            Ok(()) => {
                let repair_lines = self.repair_active_pointer();
                for line in &repair_lines {
                    self.push_log(line.clone());
                }
                self.push_log(format!("[release] Uninstalled {id}"));
                self.push_toast(
                    ToastKind::Success,
                    "Backend Removed",
                    format!("Removed backend {id}."),
                    window,
                    cx,
                );
                cx.notify();
                true
            }
            Err(e) => {
                self.refresh_versions();
                self.push_log(format!("[release] Failed to uninstall {id}: {e}"));
                self.push_toast(
                    ToastKind::Error,
                    "Uninstall Failed",
                    format!(
                        "{e} — could not remove {}. Stop the server or close any process using it, then retry.",
                        target_dir.display()
                    ),
                    window,
                    cx,
                );
                cx.notify();
                false
            }
        }
    }

    /// Stops the server (if running), then removes every installed backend and
    /// reports which ones could not be deleted.
    pub fn uninstall_all_backends(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.instances.is_empty() {
            self.stop_all_instances(window, cx);
        }
        let ids: Vec<String> = self
            .installed_versions
            .iter()
            .map(|v| v.id.clone())
            .collect();
        let mut failed: Vec<String> = Vec::new();
        for id in &ids {
            if let Err(e) = release::uninstall_version(&self.app_data_dir, id) {
                failed.push(format!("{id}: {e}"));
            }
        }
        let repair_lines = self.repair_active_pointer();
        for line in &repair_lines {
            self.push_log(line.clone());
        }
        if failed.is_empty() {
            self.push_log(format!(
                "[release] Uninstalled all {} backend(s)",
                ids.len()
            ));
            self.push_toast(
                ToastKind::Success,
                "All Backends Removed",
                format!("Removed {} backend(s).", ids.len()),
                window,
                cx,
            );
        } else {
            let detail = failed.join("; ");
            self.push_log(format!("[release] Uninstall all failed: {detail}"));
            self.push_toast(
                ToastKind::Error,
                "Uninstall Failed",
                format!("Could not remove {} backend(s): {detail}", failed.len()),
                window,
                cx,
            );
        }
        cx.notify();
    }

    pub fn confirm_uninstall_backend(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let weak = cx.weak_entity();
        let dialog_id = id.to_string();
        let description = format!(
            "Uninstall backend {id}? A running server using it will be stopped. This cannot be undone."
        );
        let margin_top = px(((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak = weak.clone();
            let dialog_id = dialog_id.clone();
            alert
                .margin_top(margin_top)
                .title("Uninstall backend")
                .description(description.clone())
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new()
                                .trigger(|button| button.cursor_pointer().label("Cancel")),
                        )
                        .child(
                            DialogAction::new().child(
                                Button::new("backend-uninstall-confirm")
                                    .label("Uninstall")
                                    .cursor_pointer()
                                    .with_variant(ButtonVariant::Danger),
                            ),
                        ),
                )
                .on_ok(move |_, window, cx| {
                    if let Some(entity) = weak.upgrade() {
                        entity.update(cx, |this, cx| {
                            this.uninstall_backend_version(&dialog_id, window, cx);
                        });
                    }
                    true
                })
        });
    }

    pub fn confirm_uninstall_all_backends(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.installed_versions.is_empty() {
            return;
        }
        let count = self.installed_versions.len();
        let weak = cx.weak_entity();
        let description = format!(
            "Uninstall all {count} backend(s)? Running servers will be stopped. This cannot be undone."
        );
        let margin_top = px(((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak = weak.clone();
            alert
                .margin_top(margin_top)
                .title("Uninstall all backends")
                .description(description.clone())
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new()
                                .trigger(|button| button.cursor_pointer().label("Cancel")),
                        )
                        .child(
                            DialogAction::new().child(
                                Button::new("backend-uninstall-all-confirm")
                                    .label("Uninstall All")
                                    .cursor_pointer()
                                    .with_variant(ButtonVariant::Danger),
                            ),
                        ),
                )
                .on_ok(move |_, window, cx| {
                    if let Some(entity) = weak.upgrade() {
                        entity.update(cx, |this, cx| this.uninstall_all_backends(window, cx));
                    }
                    true
                })
        });
    }

    pub fn auto_detect_active_gguf(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(model_path) = self.active_model_path(cx) else {
            cx.notify();
            return;
        };
        cx.notify();
        let bg_path = model_path.clone();
        cx.spawn_in(window, async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { gguf_parser::extract_model_parameters(Path::new(&bg_path)) })
                .await;
            let _ = this.update_in(cx, move |app, window, cx| {
                if app.active_model_path(cx).as_deref() != Some(model_path.as_str()) {
                    return;
                }
                match res {
                    Ok(params) => {
                        if params.block_count > 0 {
                            let ngl = (params.block_count as f32)
                                .clamp(0.0, server_mgr::GPU_LAYERS_MAX as f32);
                            app.gpu_layers = ngl as u32;
                            app.ngl_slider
                                .update(cx, |s, cx| s.set_value(ngl, window, cx));
                        }
                        app.context_input.update(cx, |inp, cx| {
                            inp.set_value(params.recommended_context.to_string(), window, cx)
                        });
                        app.sync_ctx_slider(window, cx);
                        if let Some(t) = params.temperature {
                            app.temp_input
                                .update(cx, |inp, cx| inp.set_value(format!("{t:.2}"), window, cx));
                        }
                        if let Some(p) = params.top_p {
                            app.top_p_input
                                .update(cx, |inp, cx| inp.set_value(format!("{p:.2}"), window, cx));
                        }
                        if let Some(k) = params.top_k {
                            app.top_k_input
                                .update(cx, |inp, cx| inp.set_value(k.to_string(), window, cx));
                        }
                        if let Some(m) = params.min_p {
                            app.min_p_input
                                .update(cx, |inp, cx| inp.set_value(format!("{m:.2}"), window, cx));
                        }
                        if let Some(r) = params.repeat_penalty {
                            app.repeat_penalty_input
                                .update(cx, |inp, cx| inp.set_value(format!("{r:.2}"), window, cx));
                        }
                        app.enable_jinja = params.enable_jinja;
                        if !params.mmproj_path.is_empty() {
                            app.mmproj_input.update(cx, |inp, cx| {
                                inp.set_value(params.mmproj_path.clone(), window, cx)
                            });
                        }
                        app.push_log(format!("[gguf] {}", params.summary));
                        app.push_toast(
                            ToastKind::Success,
                            "GGUF Auto-Detected",
                            params.summary,
                            window,
                            cx,
                        );
                    }
                    Err(e) => {
                        app.push_log(format!("[error] GGUF inspect: {e}"));
                        app.push_toast(ToastKind::Error, "GGUF Inspect Failed", e, window, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn import_gguf_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let app_data_dir = self.app_data_dir.clone();
        cx.spawn_in(window, async move |this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move {
                    rfd::FileDialog::new()
                        .add_filter("GGUF Models", &["gguf"])
                        .pick_file()
                })
                .await;

            if let Some(path) = picked {
                let res = models_mgr::register_external_model(&app_data_dir, &path);
                let _ = this.update_in(cx, |app, window, cx| {
                    if res.is_ok() {
                        app.refresh_models_from_disk_async(
                            window,
                            cx,
                            ModelsScanCompletion::KeepSelection,
                        );
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn import_dropped_paths(
        &mut self,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if paths.is_empty() {
            return;
        }
        if self.models_loading {
            self.push_toast(
                ToastKind::Warning,
                "Models Still Scanning",
                "Wait for the model scan to finish, then drop the file again.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        let outcome = models_mgr::import_model_paths(&self.app_data_dir, &paths);
        let first_detail = outcome.failed.first().map(|failure| {
            let file_name = failure
                .path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| failure.path.display().to_string());
            format!("{file_name}: {}", failure.reason)
        });
        let imported = outcome.imported.len();
        if imported == 0 {
            let detail = first_detail.unwrap_or_else(|| "No files were dropped.".to_string());
            self.push_toast(ToastKind::Error, "Import Failed", detail, window, cx);
        } else {
            if let Some(first_detail) = first_detail {
                let skipped = outcome.failed.len();
                self.push_toast(
                    ToastKind::Warning,
                    "Some Files Skipped",
                    format!("{skipped} file(s) could not be imported. First: {first_detail}"),
                    window,
                    cx,
                );
            }
            self.refresh_models_from_disk_async(window, cx, ModelsScanCompletion::KeepSelection);
        }
        cx.notify();
    }

    pub fn link_file_dialog(
        &mut self,
        title: &'static str,
        target: Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.spawn_in(window, async move |_this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move {
                    rfd::FileDialog::new()
                        .set_title(title)
                        .add_filter("GGUF Files", &["gguf"])
                        .pick_file()
                })
                .await;
            if let Some(path) = picked {
                let p_str = path.to_string_lossy().to_string();
                let _ = cx.update(|window, cx| {
                    target.update(cx, |inp, cx| inp.set_value(p_str, window, cx));
                });
            }
        })
        .detach();
    }

    pub fn browse_models_dir_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move { rfd::FileDialog::new().pick_folder() })
                .await;

            if let Some(dir) = picked {
                let dir_str = dir.to_string_lossy().to_string();
                let _ = this.update_in(cx, |app, window, cx| {
                    app.app_settings.models_dir = dir_str.clone();
                    let _ = settings::save_settings(&app.bootstrap_dir, &app.app_settings);
                    app.models_dir_input
                        .update(cx, |inp, cx| inp.set_value(dir_str, window, cx));
                    app.refresh_models_from_disk_async(
                        window,
                        cx,
                        ModelsScanCompletion::KeepSelection,
                    );
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn browse_appdata_dir_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move { rfd::FileDialog::new().pick_folder() })
                .await;

            if let Some(dir) = picked {
                let _ = this.update_in(cx, |app, window, cx| {
                    app.app_data_dir = dir.clone();
                    app.app_settings.app_data_dir = dir.to_string_lossy().to_string();
                    let _ = settings::save_settings(&app.bootstrap_dir, &app.app_settings);
                    app.appdata_dir_input.update(cx, |inp, cx| {
                        inp.set_value(app.app_settings.app_data_dir.clone(), window, cx)
                    });
                    app.push_log(format!(
                        "[settings] App data dir set to {} (existing backends/configs are not migrated)",
                        app.app_settings.app_data_dir
                    ));
                    app.push_toast(
                        ToastKind::Warning,
                        "App Data Dir Changed",
                        "Saved. Existing backends and configs stay in the old directory.",
                        window,
                        cx,
                    );
                    app.refresh_models_from_disk_async(
                        window,
                        cx,
                        ModelsScanCompletion::KeepSelection,
                    );
                    app.refresh_versions();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn spawn_download_poller(
        &self,
        shared: Arc<Mutex<Option<models_mgr::DownloadProgress>>>,
        finished: Arc<std::sync::atomic::AtomicBool>,
        target: download::DownloadTarget,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                if finished.load(Ordering::SeqCst) {
                    let _ = this.update(cx, |app, cx| {
                        app.active_download = None;
                        cx.notify();
                    });
                    break;
                }
                let snap = shared.lock().ok().and_then(|g| g.clone());
                let _ = this.update(cx, |app, cx| {
                    if !finished.load(Ordering::SeqCst) {
                        let percentage = snap.as_ref().map(|p| p.percentage.min(100.0) as u8);
                        download::route_download_progress(
                            target,
                            &mut app.active_download,
                            snap.clone(),
                            percentage,
                            |percent| app.update_state.set_download_progress(percent),
                        );
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn fetch_releases_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.releases_loading = true;
        let active_tag = self
            .installed_versions
            .iter()
            .find(|v| v.active)
            .map(|v| v.version.to_string())
            .unwrap_or_default();
        cx.notify();

        cx.spawn_in(window, async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { release::fetch_github_releases(&active_tag) })
                .await;

            let _ = this.update_in(cx, |app, window, cx| {
                app.releases_loading = false;
                match res {
                    Ok(list) => {
                        let preferred = app.app_settings.active_backend.clone();
                        let mut new_entries = Vec::with_capacity(list.len());
                        let mut new_subs = Vec::with_capacity(list.len());

                        for r in list.into_iter() {
                            let variants = release::available_variants_for_release(&r);
                            let default_pos =
                                variants.iter().position(|v| v == &preferred).unwrap_or(0);
                            let selected_variant = variants
                                .get(default_pos)
                                .cloned()
                                .unwrap_or_else(|| "cpu".into());
                            let labels: Vec<SharedString> = variants
                                .iter()
                                .map(|v| release::variant_dropdown_label(v).into())
                                .collect();

                            let sel = cx.new(|cx| {
                                SelectState::new(
                                    SearchableVec::new(labels),
                                    Some(IndexPath::default().row(default_pos)),
                                    window,
                                    cx,
                                )
                            });
                            let row_tag: SharedString = r.tag.clone().into();
                            let sub = cx.subscribe(
                                &sel,
                                move |this,
                                      _,
                                      ev: &SelectEvent<SearchableVec<SharedString>>,
                                      cx| {
                                    if let SelectEvent::Confirm(Some(lbl)) = ev {
                                        let v = release::variant_from_dropdown_label(lbl);
                                        if let Some(entry) =
                                            this.releases.iter_mut().find(|e| e.tag == row_tag)
                                        {
                                            entry.selected_variant = v.to_string();
                                            entry.installed =
                                                this.installed_versions.iter().any(|iv| {
                                                    iv.version == entry.tag
                                                        && iv.variant == entry.selected_variant
                                                });
                                        }
                                        cx.notify();
                                    }
                                },
                            );
                            new_subs.push(sub);

                            let installed = app.installed_versions.iter().any(|iv| {
                                iv.version == r.tag.as_str() && iv.variant == selected_variant
                            });
                            let target: String = r
                                .assets
                                .iter()
                                .take(3)
                                .map(|a| a.name.as_str())
                                .collect::<Vec<_>>()
                                .join(", ");
                            new_entries.push(ReleaseEntry {
                                tag: r.tag.clone().into(),
                                title: r.name.clone().into(),
                                date: r.published_at.clone().into(),
                                target: if target.is_empty() {
                                    "No host assets".into()
                                } else {
                                    target.into()
                                },
                                installed,
                                raw: Some(r),
                                target_select: Some(sel),
                                selected_variant,
                            });
                        }
                        app.release_subscriptions = new_subs;
                        app.releases = new_entries;
                    }
                    Err(e) => {
                        app.push_log(format!("[releases] {e}"));
                        app.push_toast(ToastKind::Error, "Check Releases Failed", e, window, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn install_release_async(
        &mut self,
        release: release::ReleaseInfo,
        variant: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_download.is_some() {
            self.push_toast(
                ToastKind::Warning,
                "Download in Progress",
                "Please wait or cancel the active download first.",
                window,
                cx,
            );
            cx.notify();
            return;
        }
        let app_data_dir = self.app_data_dir.clone();
        self.download_cancel.store(false, Ordering::SeqCst);
        let cancel = self.download_cancel.clone();
        let shared = Arc::new(Mutex::new(Some(models_mgr::DownloadProgress {
            filename: format!("{} ({variant})", release.tag),
            downloaded: 0,
            total: 0,
            percentage: 0.0,
            speed_bps: 0.0,
            status: format!("Starting install {} ({variant})...", release.tag),
        })));
        self.active_download = shared.lock().ok().and_then(|g| g.clone());
        let finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.spawn_download_poller(
            shared.clone(),
            finished.clone(),
            download::DownloadTarget::BackendRelease,
            cx,
        );
        cx.notify();

        let shared_bg = shared.clone();
        cx.spawn_in(window, async move |this, cx| {
            let v_clone = variant.clone();
            let res = cx
                .background_executor()
                .spawn(async move {
                    release::download_and_install_release(
                        &app_data_dir,
                        &release,
                        &v_clone,
                        &cancel,
                        |prog| {
                            if let Ok(mut g) = shared_bg.lock() {
                                *g = Some(prog);
                            }
                        },
                    )
                })
                .await;

            finished.store(true, Ordering::SeqCst);
            if let Ok(mut g) = shared.lock() {
                *g = None;
            }
            let _ = this.update_in(cx, |app, window, cx| {
                app.active_download = None;
                match res {
                    Ok(info) => match release::reconcile_releases(
                        &app.app_data_dir,
                        &app.bootstrap_dir,
                        &mut app.app_settings,
                        release::ReconcileRequest::Activate { id: &info.id },
                    ) {
                        Ok(outcome) => {
                            app.apply_installed_versions(&outcome.installed);
                            app.push_log(format!("[releases] Installed {}", info.id));
                            app.push_toast(
                                ToastKind::Success,
                                "Runtime Installed",
                                format!("{} is installed and active.", info.id),
                                window,
                                cx,
                            );
                        }
                        Err(e) => {
                            app.refresh_versions();
                            app.push_log(format!(
                                "[error] Installed {} but failed to save settings: {e}",
                                info.id
                            ));
                            app.push_toast(
                                ToastKind::Error,
                                "Install Settings Not Saved",
                                format!(
                                    "{} was extracted, but saving active backend failed: {e}",
                                    info.id
                                ),
                                window,
                                cx,
                            );
                        }
                    },
                    Err(e) => {
                        app.push_log(format!("[error] Release install: {e}"));
                        if e == download::DOWNLOAD_CANCELLED {
                            app.push_toast(
                                ToastKind::Info,
                                "Cancelling",
                                "Stopping active download...",
                                window,
                                cx,
                            );
                        } else {
                            app.push_toast(ToastKind::Error, "Install Failed", e, window, cx);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn init_update_runtime(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(exe_path) = self.app_exe_path.clone() {
            let old_path = updater::old_executable_path(&exe_path);
            if old_path.exists() {
                self.push_log(format!(
                    "[update] Previous executable kept for recovery at {}",
                    old_path.display()
                ));
                let cleanup_old_path = old_path.clone();
                cx.spawn_in(window, async move |this, cx| {
                    cx.background_executor()
                        .timer(updater::OLD_CLEANUP_DELAY)
                        .await;
                    let result = cx
                        .background_executor()
                        .spawn(async move { updater::cleanup_old_executable(&exe_path) })
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        match result {
                            Ok(true) => app.push_log(format!(
                                "[update] Removed previous executable {}",
                                cleanup_old_path.display()
                            )),
                            Ok(false) => {}
                            Err(error) => app.push_log(format!("[warn] [update] {error}")),
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
        }

        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(updater::STARTUP_CHECK_DELAY)
                .await;
            loop {
                let updated = this.update_in(cx, |app, window, cx| {
                    let due = app
                        .update_state
                        .last_check
                        .is_none_or(|at| at.elapsed() >= updater::AUTO_CHECK_INTERVAL);
                    if app.app_settings.auto_update
                        && !app.update_state.is_staged()
                        && !app.update_state.is_busy()
                        && due
                        && updater::updates_supported()
                    {
                        app.check_for_updates_async(window, cx);
                    }
                });
                if updated.is_err() {
                    break;
                }
                cx.background_executor()
                    .timer(updater::AUTO_CHECK_INTERVAL)
                    .await;
            }
        })
        .detach();
    }

    pub fn check_for_updates_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !updater::updates_supported() {
            return;
        }
        if let Err(error) = self.update_state.begin_check() {
            self.push_log(format!("[update] {error}"));
            cx.notify();
            return;
        }
        self.push_log("[update] Checking for updates");
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { updater::check_for_update(updater::current_version()) })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                let outcome = app.update_state.apply_check_result(result);
                match outcome {
                    Some(updater::CheckOutcome::UpToDate) => {
                        app.push_log(format!(
                            "[update] Up to date (running v{})",
                            updater::current_version()
                        ));
                    }
                    Some(updater::CheckOutcome::Available(update)) => {
                        app.push_log(format!(
                            "[update] Update {} is available",
                            update.version_label()
                        ));
                        if app.app_settings.auto_update {
                            if update.has_usable_digest() {
                                app.download_update_async(window, cx);
                            } else {
                                let reason =
                                    match updater::resolve_digest(update.asset.digest.as_deref()) {
                                        Ok(None) => {
                                            "the release publishes no SHA-256 digest".to_string()
                                        }
                                        Err(error) => {
                                            format!(
                                                "the published SHA-256 digest is unusable ({error})"
                                            )
                                        }
                                        Ok(Some(_)) => String::new(),
                                    };
                                app.push_log(format!(
                                    "[warn] [update] Auto-update skipped {}: {}",
                                    update.version_label(),
                                    reason
                                ));
                            }
                        }
                    }
                    None => {
                        if let updater::UpdatePhase::Error { message, .. } = &app.update_state.phase
                        {
                            let message = message.clone();
                            app.push_log(format!("[error] [update] Check failed: {message}"));
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn download_update_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !updater::updates_supported() {
            return;
        }
        let update = match self.update_state.begin_download() {
            Ok(update) => update,
            Err(error) => {
                self.push_log(format!("[update] {error}"));
                cx.notify();
                return;
            }
        };
        if self.active_download.is_some() {
            let message =
                "Another download is in progress. Try again when it finishes.".to_string();
            self.update_state
                .apply_download_failure(message.clone(), Some(update.release_url.clone()));
            self.push_log(format!("[warn] [update] {message}"));
            cx.notify();
            return;
        }
        let Some(exe_path) = self.app_exe_path.clone() else {
            let message = "Cannot locate the running executable.".to_string();
            self.update_state
                .apply_download_failure(message.clone(), Some(update.release_url.clone()));
            self.push_log(format!("[error] [update] {message}"));
            cx.notify();
            return;
        };
        if update.asset.digest.is_none() {
            self.push_log(format!(
                "[warn] [update] {} publishes no SHA-256 digest; the download cannot be verified",
                update.version_label()
            ));
        }
        self.push_log(format!("[update] Downloading {}", update.version_label()));
        let version = update.version_label();
        let release_url = update.release_url.clone();
        let filename = format!("{} {}", updater::APP_DISPLAY_NAME, version);
        self.download_cancel.store(false, Ordering::SeqCst);
        let cancel = self.download_cancel.clone();
        let shared = Arc::new(Mutex::new(Some(models_mgr::DownloadProgress {
            filename: filename.clone(),
            downloaded: 0,
            total: update.asset.size,
            percentage: 0.0,
            speed_bps: 0.0,
            status: format!("Starting download {version}..."),
        })));
        self.active_download = shared.lock().ok().and_then(|g| g.clone());
        let finished = Arc::new(AtomicBool::new(false));
        self.spawn_download_poller(
            shared.clone(),
            finished.clone(),
            download::DownloadTarget::AppUpdate,
            cx,
        );
        cx.notify();

        let shared_bg = shared.clone();
        let version_bg = version.clone();
        let filename_bg = filename.clone();
        let update_for_download = update.clone();
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let started = std::time::Instant::now();
                    updater::download_and_stage_update(
                        &exe_path,
                        &update_for_download,
                        &cancel,
                        |received, total| {
                            let percent = received
                                .saturating_mul(100)
                                .checked_div(total)
                                .unwrap_or(0)
                                .min(100) as u8;
                            let elapsed = started.elapsed().as_secs_f64();
                            let speed_bps = if elapsed > 0.05 {
                                received as f64 / elapsed
                            } else {
                                0.0
                            };
                            if let Ok(mut slot) = shared_bg.lock() {
                                *slot = Some(models_mgr::DownloadProgress {
                                    filename: filename_bg.clone(),
                                    downloaded: received,
                                    total,
                                    percentage: percent as f32,
                                    speed_bps,
                                    status: format!("Downloading {version_bg}"),
                                });
                            }
                        },
                    )
                })
                .await;
            finished.store(true, Ordering::SeqCst);
            if let Ok(mut g) = shared.lock() {
                *g = None;
            }
            let _ = this.update_in(cx, |app, _window, cx| {
                app.active_download = None;
                match result {
                    Ok(old_path) => {
                        app.update_ready_dismissed = false;
                        app.update_state.mark_staged(version.clone());
                        app.push_log(format!(
                            "[update] Downloaded {}; previous executable kept at {}",
                            version,
                            old_path.display()
                        ));
                    }
                    Err(error) if error == download::DOWNLOAD_CANCELLED => {
                        app.push_log(format!("[update] Download cancelled for {version}"));
                        app.update_state.cancel_download(update);
                    }
                    Err(error) => {
                        app.push_log(format!("[error] [update] Download failed: {error}"));
                        app.update_state
                            .apply_download_failure(error, Some(release_url));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn on_update_primary_click(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !updater::updates_supported() {
            return;
        }
        let action =
            updater::primary_action(&self.update_state.phase, self.app_settings.auto_update);
        match action {
            updater::PrimaryAction::CheckForUpdates => self.check_for_updates_async(window, cx),
            updater::PrimaryAction::Download(_) => self.download_update_async(window, cx),
            updater::PrimaryAction::RestartToUpdate => self.restart_to_update(window, cx),
            updater::PrimaryAction::Checking | updater::PrimaryAction::Downloading(_) => {}
        }
    }

    pub fn set_auto_update(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.app_settings.auto_update = enabled;
        match settings::save_settings(&self.bootstrap_dir, &self.app_settings) {
            Ok(()) => self.push_log(format!(
                "[settings] Auto-update {}",
                if enabled { "enabled" } else { "disabled" }
            )),
            Err(error) => {
                self.push_log(format!(
                    "[error] [settings] Failed to save auto-update preference: {error}"
                ));
                self.push_toast(ToastKind::Error, "Save Settings Failed", error, window, cx);
            }
        }
        cx.notify();
    }

    pub fn restart_to_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.update_state.is_staged() {
            return;
        }
        let running = self.instances.len();
        if running == 0 {
            self.perform_restart_update(window, cx);
            return;
        }
        let weak = cx.weak_entity();
        let description = if running == 1 {
            "1 server is running. Restarting stops it and applies the update.".to_string()
        } else {
            format!("{running} servers are running. Restarting stops them and applies the update.")
        };
        let margin_top = px(((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak = weak.clone();
            alert
                .margin_top(margin_top)
                .title("Restart to update")
                .description(description.clone())
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new()
                                .trigger(|button| button.cursor_pointer().label("Cancel")),
                        )
                        .child(
                            DialogAction::new().child(
                                Button::new("update-restart-confirm")
                                    .label("Restart")
                                    .cursor_pointer()
                                    .with_variant(ButtonVariant::Danger),
                            ),
                        ),
                )
                .on_ok(move |_, window, cx| {
                    if let Some(entity) = weak.upgrade() {
                        entity.update(cx, |this, cx| {
                            this.perform_restart_update(window, cx);
                        });
                    }
                    true
                })
        });
    }

    fn perform_restart_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let version = match &self.update_state.phase {
            updater::UpdatePhase::Staged { version } => version.clone(),
            _ => return,
        };
        let Some(exe_path) = self.app_exe_path.clone() else {
            let message = "Cannot locate the running executable.".to_string();
            self.push_log(format!("[error] [update] {message}"));
            self.push_toast(ToastKind::Error, "Restart Failed", message, window, cx);
            return;
        };
        match updater::spawn_restarted_app(&exe_path) {
            Ok(()) => {
                self.push_log(format!("[update] Restarting to apply {version}"));
                cx.notify();
                cx.quit();
            }
            Err(message) => {
                self.push_log(format!("[error] [update] {message}"));
                self.push_toast(ToastKind::Error, "Restart Failed", message, window, cx);
                cx.notify();
            }
        }
    }

    pub fn open_update_release_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let url = self
            .update_state
            .phase
            .error_release_url()
            .unwrap_or(updater::RELEASES_PAGE_URL)
            .to_string();
        match open_url_in_browser(&url) {
            Ok(()) => self.push_log(format!("[update] Opening release page {url}")),
            Err(error) => {
                self.push_log(format!(
                    "[error] [update] Failed to open release page: {error}"
                ));
                self.push_toast(
                    ToastKind::Error,
                    "Open Release Page Failed",
                    error,
                    window,
                    cx,
                );
            }
        }
    }

    pub fn open_webui(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(server) = self.instance(id) else {
            self.push_toast(
                ToastKind::Warning,
                "Server Not Running",
                "Start llama-server before opening the WebUI.",
                window,
                cx,
            );
            return;
        };
        let host = instance::connect_host(&server.host).to_string();
        let port = server.port;
        let url = format!("http://{host}:{port}");

        match open_url_in_browser(&url) {
            Ok(()) => {
                self.push_log(format!("[ui] Opening llama.cpp WebUI at {url}"));
                self.push_toast(ToastKind::Info, "Opening WebUI", url, window, cx);
            }
            Err(e) => {
                self.push_log(format!("[error] Failed to open WebUI: {e}"));
                self.push_toast(ToastKind::Error, "Open WebUI Failed", e, window, cx);
            }
        }
    }
}

/// Opens `url` in the platform's default browser.
fn open_url_in_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // `start` is a cmd builtin; the empty string supplies the window title.
        crate::backend::cmd_exec::hidden_command("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk_model(name: &str, path: &str) -> models_mgr::ModelInfo {
        models_mgr::ModelInfo {
            name: name.into(),
            path: path.into(),
            size_bytes: 2 * 1024 * 1024,
            size_formatted: "2.00 MB".into(),
            quant: "Q4_K_M".into(),
            is_external: false,
        }
    }

    fn active_paths(models: &[LocalModel]) -> Vec<&str> {
        models
            .iter()
            .filter(|m| m.is_active)
            .map(|m| m.path.as_str())
            .collect()
    }

    #[test]
    fn default_model_by_path_is_active() {
        let disk = vec![
            disk_model("a.gguf", "/models/a.gguf"),
            disk_model("b.gguf", "/models/b.gguf"),
        ];
        let built = build_local_models(disk, "/models/b.gguf", None);
        assert_eq!(active_paths(&built), vec!["/models/b.gguf"]);
    }

    #[test]
    fn meaningful_error_search_prefers_latest_error_line() {
        let lines = vec![
            "[System] starting".to_string(),
            "error: failed to load model".to_string(),
            "still working".to_string(),
        ];
        assert_eq!(
            LlamaManagerApp::last_meaningful_error(&lines),
            "error: failed to load model"
        );
    }

    #[test]
    fn meaningful_error_search_falls_back_and_shortens() {
        let long = "x".repeat(200);
        let lines = vec!["[System] starting".to_string(), long.clone()];
        let snippet = LlamaManagerApp::last_meaningful_error(&lines);
        assert_eq!(snippet.chars().count(), 160);
        assert!(snippet.ends_with("..."));
        assert!(LlamaManagerApp::last_meaningful_error(&[]).is_empty());
    }

    #[test]
    fn first_model_is_active_without_default() {
        let disk = vec![
            disk_model("a.gguf", "/models/a.gguf"),
            disk_model("b.gguf", "/models/b.gguf"),
        ];
        let built = build_local_models(disk, "", None);
        assert_eq!(active_paths(&built), vec!["/models/a.gguf"]);
    }

    #[test]
    fn selected_model_stays_active_over_default() {
        let disk = vec![
            disk_model("a.gguf", "/models/a.gguf"),
            disk_model("b.gguf", "/models/b.gguf"),
        ];
        let built = build_local_models(disk, "/models/b.gguf", Some("/models/a.gguf"));
        assert_eq!(active_paths(&built), vec!["/models/a.gguf"]);
    }

    #[test]
    fn missing_selected_keeps_default_active() {
        let disk = vec![
            disk_model("a.gguf", "/models/a.gguf"),
            disk_model("b.gguf", "/models/b.gguf"),
        ];
        let built = build_local_models(disk, "/models/b.gguf", Some("/models/gone.gguf"));
        assert_eq!(active_paths(&built), vec!["/models/b.gguf"]);
    }

    #[test]
    fn missing_selected_and_default_falls_back_to_first() {
        let disk = vec![
            disk_model("a.gguf", "/models/a.gguf"),
            disk_model("b.gguf", "/models/b.gguf"),
        ];
        let built = build_local_models(
            disk,
            "/models/gone-default.gguf",
            Some("/models/gone-selected.gguf"),
        );
        assert_eq!(active_paths(&built), vec!["/models/a.gguf"]);
    }

    fn built_models(items: &[(&str, &str)]) -> Vec<LocalModel> {
        let disk = items
            .iter()
            .map(|(name, path)| disk_model(name, path))
            .collect();
        build_local_models(disk, "", None)
    }

    #[test]
    fn default_choice_follows_default_not_active_model() {
        let models = built_models(&[("a.gguf", "/models/a.gguf"), ("b.gguf", "/models/b.gguf")]);
        let (choices, index) = default_model_select_choices(&models, "b.gguf");
        assert_eq!(
            choices,
            vec![SharedString::from("a.gguf"), SharedString::from("b.gguf")]
        );
        assert_eq!(index, Some(1));
    }

    #[test]
    fn default_choice_matches_model_path() {
        let models = built_models(&[("a.gguf", "/models/a.gguf"), ("b.gguf", "/models/b.gguf")]);
        let (choices, index) = default_model_select_choices(&models, "/models/b.gguf");
        assert_eq!(choices.len(), 2);
        assert_eq!(index, Some(1));
    }

    #[test]
    fn missing_default_choice_is_appended_and_selected() {
        let models = built_models(&[("a.gguf", "/models/a.gguf"), ("b.gguf", "/models/b.gguf")]);
        let (choices, index) = default_model_select_choices(&models, "gone.gguf");
        assert_eq!(choices.len(), 3);
        assert_eq!(choices[2].as_ref(), "gone.gguf (missing)");
        assert_eq!(index, Some(2));
    }

    #[test]
    fn empty_default_choice_selects_first_model() {
        let models = built_models(&[("a.gguf", "/models/a.gguf"), ("b.gguf", "/models/b.gguf")]);
        let (choices, index) = default_model_select_choices(&models, "");
        assert_eq!(choices.len(), 2);
        assert_eq!(index, Some(0));
    }

    #[test]
    fn missing_default_choice_is_appended_without_models() {
        let models = built_models(&[]);
        let (choices, index) = default_model_select_choices(&models, "/models/gone.gguf");
        assert_eq!(
            choices,
            vec![
                SharedString::from("No models installed"),
                SharedString::from("gone.gguf (missing)")
            ]
        );
        assert_eq!(index, Some(1));
    }

    #[test]
    fn empty_default_choice_without_models() {
        let models = built_models(&[]);
        let (choices, index) = default_model_select_choices(&models, "");
        assert_eq!(choices, vec![SharedString::from("No models installed")]);
        assert_eq!(index, Some(0));
    }

    #[test]
    fn scan_selection_keeps_existing_path() {
        let models = built_models(&[("a.gguf", "/models/a.gguf"), ("b.gguf", "/models/b.gguf")]);
        assert_eq!(
            scan_selection(Some("/models/b.gguf"), &models),
            ScanSelection::Keep
        );
    }

    #[test]
    fn scan_selection_falls_back_to_default() {
        let disk = vec![
            disk_model("a.gguf", "/models/a.gguf"),
            disk_model("b.gguf", "/models/b.gguf"),
        ];
        let models = build_local_models(disk, "/models/b.gguf", Some("/models/gone.gguf"));
        assert_eq!(
            scan_selection(Some("/models/gone.gguf"), &models),
            ScanSelection::Fallback("/models/b.gguf".into())
        );
    }

    #[test]
    fn scan_selection_falls_back_to_first() {
        let disk = vec![
            disk_model("a.gguf", "/models/a.gguf"),
            disk_model("b.gguf", "/models/b.gguf"),
        ];
        let models = build_local_models(
            disk,
            "/models/gone-default.gguf",
            Some("/models/gone-selected.gguf"),
        );
        assert_eq!(
            scan_selection(Some("/models/gone-selected.gguf"), &models),
            ScanSelection::Fallback("/models/a.gguf".into())
        );
    }

    #[test]
    fn scan_selection_selects_active_when_previous_was_none() {
        let models = built_models(&[("a.gguf", "/models/a.gguf"), ("b.gguf", "/models/b.gguf")]);
        assert_eq!(
            scan_selection(None, &models),
            ScanSelection::Fallback("/models/a.gguf".into())
        );
    }

    #[test]
    fn scan_selection_clears_without_models() {
        let models = built_models(&[]);
        assert_eq!(
            scan_selection(Some("/models/a.gguf"), &models),
            ScanSelection::Clear
        );
    }

    #[test]
    fn default_missing_label_uses_filename() {
        assert_eq!(default_model_display_name("/models/a.gguf"), "a.gguf");
        assert_eq!(default_model_display_name("a.gguf"), "a.gguf");
    }
}
