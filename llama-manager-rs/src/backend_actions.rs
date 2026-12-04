use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::Ordering,
};
use std::time::Duration;

use gpui_kit::component::IndexPath;
use gpui_kit::component::input::InputState;
use gpui_kit::component::select::{SearchableVec, SelectEvent, SelectState};
use gpui_kit::{App, AppContext as _, Context, Entity, SharedString, Window};

use crate::LlamaManagerApp;
use crate::backend::{
    gguf_parser, hardware, models_mgr, release_mgr,
    server_mgr::{self, ServerConfig},
    settings,
};
use crate::models::{
    BackendOption, ExecMode, HfModelFile, InstalledVersion, LocalModel, ReleaseEntry,
    ToastKind,
};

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

impl LlamaManagerApp {
    pub fn active_model_path(&self, cx: &App) -> Option<String> {
        let selected_name = self.model_select.read(cx).selected_value().cloned();
        if let Some(name) = selected_name {
            if let Some(m) = self.local_models.iter().find(|m| m.filename == name) {
                return Some(m.path.clone());
            }
        }
        self.local_models.first().map(|m| m.path.clone())
    }

    pub fn sync_runtime_state(&mut self) {
        self.server_running = self.server_runtime.poll_alive();
        if let Ok(logs) = self.server_runtime.logs.lock() {
            self.console_logs = logs
                .iter()
                .map(|l| SharedString::from(l.clone()))
                .collect();
        }
    }

    pub fn refresh_models_from_disk(&mut self, _cx: &mut Context<Self>) {
        let models_dir = PathBuf::from(&self.app_settings.models_dir);
        let disk_models = models_mgr::list_local_models(&models_dir, &self.app_data_dir);
        let default_model = self.app_settings.default_model.clone();

        self.local_models = disk_models
            .into_iter()
            .enumerate()
            .map(|(i, m)| LocalModel {
                is_active: if !default_model.is_empty() {
                    m.name == default_model || m.path == default_model
                } else {
                    i == 0
                },
                filename: m.name.into(),
                path: m.path,
                quant: m.quant.into(),
                size: m.size_formatted.into(),
                modified: m.modified_at.into(),
                is_external: m.is_external,
            })
            .collect();
    }

    pub fn sync_select_models(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let names: Vec<SharedString> = if self.local_models.is_empty() {
            vec!["No models installed".into()]
        } else {
            self.local_models.iter().map(|m| m.filename.clone()).collect()
        };
        let active_idx = self
            .local_models
            .iter()
            .position(|m| m.is_active)
            .unwrap_or(0);

        self.model_select.update(cx, |sel, cx| {
            sel.set_items(SearchableVec::new(names.clone()), window, cx);
            sel.set_selected_index(Some(IndexPath::default().row(active_idx)), window, cx);
        });
        self.default_model_select.update(cx, |sel, cx| {
            sel.set_items(SearchableVec::new(names), window, cx);
            sel.set_selected_index(Some(IndexPath::default().row(active_idx)), window, cx);
        });
    }

    pub fn refresh_versions_and_backends(&mut self) {
        let versions = release_mgr::get_installed_versions(
            &self.app_data_dir,
            &self.app_settings.active_version,
        );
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

        let active_variant = self.app_settings.active_backend.clone();
        let mut opts = Vec::new();

        if self.hw_info.has_nvidia || cfg!(target_os = "windows") || cfg!(target_os = "linux") {
            let installed = versions.iter().any(|v| v.variant == "cuda");
            opts.push(BackendOption {
                id: "cuda".into(),
                name: "CUDA (NVIDIA)".into(),
                desc: "Hardware-accelerated inference for NVIDIA RTX / GTX GPUs.".into(),
                installed,
                active: active_variant == "cuda",
            });
        }
        if cfg!(target_os = "macos") {
            let installed = versions.iter().any(|v| v.variant == "metal");
            opts.push(BackendOption {
                id: "metal".into(),
                name: "Apple Metal".into(),
                desc: "Unified memory GPU acceleration on Apple Silicon / Mac.".into(),
                installed,
                active: active_variant == "metal",
            });
        }
        let vulkan_installed = versions.iter().any(|v| v.variant == "vulkan");
        opts.push(BackendOption {
            id: "vulkan".into(),
            name: "Vulkan".into(),
            desc: "Cross-vendor GPU acceleration for AMD, Intel, and NVIDIA.".into(),
            installed: vulkan_installed,
            active: active_variant == "vulkan",
        });

        let cpu_installed = versions.iter().any(|v| v.variant == "cpu");
        opts.push(BackendOption {
            id: "cpu".into(),
            name: "CPU (AVX2 / ARM)".into(),
            desc: "Fallback host CPU execution with zero GPU VRAM allocation.".into(),
            installed: cpu_installed,
            active: active_variant == "cpu",
        });

        self.backends = opts;
    }

    /// Activates the newest installed backend for `variant` and persists both
    /// the variant and its version id, so the next start launches that binary
    /// (C-04).
    pub fn activate_backend_variant(&mut self, variant: &str) {
        let newest = self
            .installed_versions
            .iter()
            .filter(|v| v.variant == variant)
            .max_by(|a, b| a.id.cmp(&b.id))
            .map(|v| v.id.clone());
        self.app_settings.active_backend = variant.to_string();
        self.app_settings.active_version = newest.unwrap_or_default();
        let _ = settings::save_settings(&self.app_data_dir, &self.app_settings);
        self.refresh_versions_and_backends();
    }

    pub fn collect_server_config(&self, cx: &App) -> ServerConfig {
        let mut cfg = ServerConfig::default();
        cfg.model_path = self.active_model_path(cx).unwrap_or_default();
        cfg.models_dir = self.models_dir_input.read(cx).value().to_string();
        cfg.execution_mode = match self.exec_mode {
            ExecMode::GpuOnly => "gpu",
            ExecMode::CpuOnly => "cpu",
            ExecMode::Custom => "custom",
        }
        .to_string();
        cfg.host = self.host_input.read(cx).value().to_string();
        cfg.port = self.port_input.read(cx).value().trim().parse().unwrap_or(8080);
        cfg.gpu_layers = self.gpu_layers as i32;
        cfg.threads = self.cpu_threads as i32;
        cfg.context_size = self.context_input.read(cx).value().trim().parse().unwrap_or(4096);
        cfg.max_predict = self.max_predict_input.read(cx).value().trim().parse().unwrap_or(-1);
        cfg.flash_attention = self.flash_attention;
        cfg.router_mode = self.router_mode;
        cfg.extra_args = self.extra_args_input.read(cx).value().to_string();

        cfg.temperature = self.temp_input.read(cx).value().trim().parse().unwrap_or(0.7);
        cfg.top_p = self.top_p_input.read(cx).value().trim().parse().unwrap_or(0.9);
        cfg.top_k = self.top_k_input.read(cx).value().trim().parse().unwrap_or(40);
        cfg.min_p = self.min_p_input.read(cx).value().trim().parse().unwrap_or(0.05);
        cfg.typical_p = self.typical_input.read(cx).value().trim().parse().unwrap_or(1.0);
        cfg.repeat_penalty = self
            .repeat_penalty_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(1.1);
        cfg.repeat_last_n = self
            .repeat_last_n_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(64);
        cfg.presence_penalty = self
            .presence_penalty_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(0.0);
        cfg.frequency_penalty = self
            .frequency_penalty_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(0.0);
        cfg.seed = self.seed_input.read(cx).value().trim().parse().unwrap_or(-1);

        cfg.batch_size = self.batch_input.read(cx).value().trim().parse().unwrap_or(512);
        cfg.micro_batch_size = self
            .micro_batch_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(512);
        cfg.cache_type_k = match self.cache_k_select.read(cx).selected_value() {
            Some(v) if v.starts_with("q8_0") => "q8_0",
            Some(v) if v.starts_with("q4_0") => "q4_0",
            _ => "f16",
        }
        .to_string();
        cfg.cache_type_v = match self.cache_v_select.read(cx).selected_value() {
            Some(v) if v.starts_with("q8_0") => "q8_0",
            Some(v) if v.starts_with("q4_0") => "q4_0",
            _ => "f16",
        }
        .to_string();
        cfg.mlock = self.mlock;
        cfg.no_mmap = self.no_mmap;

        cfg.parallel_slots = self
            .parallel_slots_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(1);
        cfg.cont_batching = self.cont_batching;
        cfg.threads_http = self
            .threads_http_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(0);
        cfg.threads_batch = self
            .threads_batch_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(0);
        cfg.embedding = self.enable_embedding;
        cfg.metrics = self.enable_metrics;

        cfg.main_gpu = self.main_gpu_input.read(cx).value().trim().parse().unwrap_or(0);
        cfg.split_mode = self
            .split_mode_select
            .read(cx)
            .selected_value()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "none".into());
        cfg.rope_scaling = self
            .rope_scaling_select
            .read(cx)
            .selected_value()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "none".into());
        cfg.rope_scale = self
            .rope_scale_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(1.0);
        cfg.rope_freq_base = self
            .rope_freq_base_input
            .read(cx)
            .value()
            .trim()
            .parse()
            .unwrap_or(0.0);

        cfg.mmproj_path = self.mmproj_input.read(cx).value().to_string();
        cfg.draft_model_path = self.draft_model_input.read(cx).value().to_string();
        cfg.enable_jinja = self.enable_jinja;
        cfg.reasoning_format = match self.reasoning_format_select.read(cx).selected_value() {
            Some(v) if v.contains("Legacy") => "deepseek-legacy",
            Some(v) if v.contains("DeepSeek") => "deepseek",
            _ => "none",
        }
        .to_string();
        cfg.reasoning_effort = match self.reasoning_effort_select.read(cx).selected_value() {
            Some(v) if v.eq_ignore_ascii_case("low") => "low",
            Some(v) if v.eq_ignore_ascii_case("medium") => "medium",
            Some(v) if v.eq_ignore_ascii_case("high") => "high",
            Some(v) if v.eq_ignore_ascii_case("max") => "max",
            Some(v) if v.eq_ignore_ascii_case("off") => "off",
            _ => "auto",
        }
        .to_string();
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
        self.gpu_layers = cfg.gpu_layers.clamp(0, 99) as u32;
        let threads_val = cfg.threads.max(1) as u32;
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
        self.enable_metrics = cfg.metrics;
        self.enable_jinja = cfg.enable_jinja;

        self.host_input
            .update(cx, |i, cx| i.set_value(cfg.host.clone(), window, cx));
        self.port_input
            .update(cx, |i, cx| i.set_value(cfg.port.to_string(), window, cx));
        self.context_input.update(cx, |i, cx| {
            i.set_value(cfg.context_size.to_string(), window, cx)
        });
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
        self.extra_args_input.update(cx, |i, cx| {
            i.set_value(cfg.extra_args.clone(), window, cx)
        });
        self.mmproj_input.update(cx, |i, cx| {
            i.set_value(cfg.mmproj_path.clone(), window, cx)
        });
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
        let mut cfg = server_mgr::load_model_config(&self.app_data_dir, Path::new(&model_path));
        if cfg.threads <= 0 {
            cfg.threads = self.hw_info.cores.max(1) as i32;
        }
        self.apply_server_config_to_ui(&cfg, window, cx);
        self.push_log(format!(
            "[config] Loaded profile for {}",
            Path::new(&model_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&model_path)
        ));
    }

    pub fn select_model_by_index(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if idx >= self.local_models.len() {
            return;
        }
        for (i, item) in self.local_models.iter_mut().enumerate() {
            item.is_active = i == idx;
        }
        self.model_select.update(cx, |sel, cx| {
            sel.set_selected_index(Some(IndexPath::default().row(idx)), window, cx);
        });
        self.load_active_model_config(window, cx);
        cx.notify();
    }

    pub fn save_current_model_config(&mut self, cx: &mut Context<Self>) {
        let cfg = self.collect_server_config(cx);
        if cfg.model_path.is_empty() {
            self.push_log("[warn] No model selected; configuration not written to disk.");
            cx.notify();
            return;
        }
        match server_mgr::save_model_config(&self.app_data_dir, Path::new(&cfg.model_path), &cfg) {
            Ok(()) => {
                let name = Path::new(&cfg.model_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("model")
                    .to_string();
                self.status_message = format!("Saved configuration for {name}").into();
                self.push_log(format!("[config] Saved {}", cfg.model_path));
                self.push_toast(
                    ToastKind::Success,
                    "Configuration Saved",
                    format!("Saved launch profile for {name}."),
                    cx,
                );
            }
            Err(e) => {
                self.status_message = format!("Save failed: {e}").into();
                self.push_log(format!("[error] Save config failed: {e}"));
                self.push_toast(ToastKind::Error, "Save Failed", e, cx);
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
                app.refresh_versions_and_backends();
                app.push_log(format!(
                    "[hw] Detected {} · {} ({})",
                    hw.platform_display, hw.gpu_name, hw.vram
                ));
                cx.notify();
            });
        })
        .detach();
    }

    pub fn start_server(&mut self, cx: &mut Context<Self>) {
        let cfg = self.collect_server_config(cx);
        if models_mgr::is_projector_file(Path::new(&cfg.model_path)) {
            let msg = "Selected file is a vision projector (mmproj), not a main model. Choose a .gguf model and put the projector in Configuration → Vision (--mmproj).";
            self.status_message = msg.into();
            self.push_log(format!("[error] {msg}"));
            self.push_toast(ToastKind::Error, "Invalid Model", msg.to_string(), cx);
            cx.notify();
            return;
        }
        if !cfg.model_path.is_empty() {
            let _ = server_mgr::save_model_config(
                &self.app_data_dir,
                Path::new(&cfg.model_path),
                &cfg,
            );
        }
        let bin_dir = release_mgr::resolve_active_bin_dir(
            &self.app_data_dir,
            &self.app_settings.active_version,
            &self.app_settings.active_backend,
        );
        match self.server_runtime.start(&bin_dir, &cfg) {
            Ok(()) => {
                self.server_running = true;
                self.status_message =
                    format!("Server running on {}:{}", cfg.host, cfg.port).into();
                let model_name = Path::new(&cfg.model_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("model");
                self.push_toast(
                    ToastKind::Success,
                    "Server Running",
                    format!("llama-server started with model {model_name}"),
                    cx,
                );
                self.spawn_log_poller(cx);
            }
            Err(e) => {
                self.server_running = false;
                self.status_message = e.clone().into();
                self.server_runtime.append_log(format!("[error] {e}"));
                self.push_toast(ToastKind::Error, "Start Server Failed", e, cx);
            }
        }
        self.sync_runtime_state();
        cx.notify();
    }

    pub fn stop_server(&mut self, cx: &mut Context<Self>) {
        let was_running = self.server_running;
        self.server_runtime.stop();
        self.server_running = false;
        self.server_runtime
            .append_log("[llama-manager] Server stopped.".into());
        self.status_message = "Server stopped".into();
        if was_running {
            self.push_toast(
                ToastKind::Info,
                "Server Stopped",
                "llama-server process stopped.",
                cx,
            );
        }
        self.sync_runtime_state();
        cx.notify();
    }

    /// True when the given installed backend directory is the one the running
    /// server was launched from.
    fn is_backend_in_use(&self, target_dir: &Path) -> bool {
        // Prefer the directory the live child was actually launched from; it is
        // authoritative even if `active_version` was already cleared.
        if let Some(bin_dir) = self.server_runtime.running_bin_dir() {
            return same_dir(&bin_dir, target_dir);
        }
        if self.server_running {
            let resolved = release_mgr::resolve_active_bin_dir(
                &self.app_data_dir,
                &self.app_settings.active_version,
                &self.app_settings.active_backend,
            );
            return same_dir(&resolved, target_dir);
        }
        false
    }

    /// Clears the persisted active version when the removed backend was it.
    fn forget_active_version(&mut self, id: &str) {
        if self.app_settings.active_version == id {
            self.app_settings.active_version.clear();
            let _ = settings::save_settings(&self.app_data_dir, &self.app_settings);
        }
    }

    /// Recomputes the "installed" flag of the GitHub release rows.
    fn sync_release_installed_flags(&mut self) {
        for entry in &mut self.releases {
            entry.installed = self
                .installed_versions
                .iter()
                .any(|iv| iv.version == entry.tag && iv.variant == entry.selected_variant);
        }
    }

    /// Uninstalls one backend, stopping the server first when it is running
    /// from that directory, and reports the real result to the user.
    pub fn uninstall_backend_version(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let target_dir = self.app_data_dir.join("backends").join(id);
        if self.is_backend_in_use(&target_dir) {
            self.push_log(format!(
                "[release] Stopping server before uninstalling {id}"
            ));
            self.stop_server(cx);
        }

        match release_mgr::uninstall_version(&self.app_data_dir, id) {
            Ok(()) => {
                self.forget_active_version(id);
                self.refresh_versions_and_backends();
                self.sync_release_installed_flags();
                self.push_log(format!("[release] Uninstalled {id}"));
                self.push_toast(
                    ToastKind::Success,
                    "Backend Removed",
                    format!("Removed backend {id}."),
                    cx,
                );
                cx.notify();
                true
            }
            Err(e) => {
                self.refresh_versions_and_backends();
                self.push_log(format!("[release] Failed to uninstall {id}: {e}"));
                self.push_toast(
                    ToastKind::Error,
                    "Uninstall Failed",
                    format!(
                        "{e} — could not remove {}. Stop the server or close any process using it, then retry.",
                        target_dir.display()
                    ),
                    cx,
                );
                cx.notify();
                false
            }
        }
    }

    /// Stops the server (if running), then removes every installed backend and
    /// reports which ones could not be deleted.
    pub fn uninstall_all_backends(&mut self, cx: &mut Context<Self>) {
        if self.server_running {
            self.stop_server(cx);
        }
        let ids: Vec<String> = self
            .installed_versions
            .iter()
            .map(|v| v.id.clone())
            .collect();
        let mut failed: Vec<String> = Vec::new();
        for id in &ids {
            match release_mgr::uninstall_version(&self.app_data_dir, id) {
                Ok(()) => self.forget_active_version(id),
                Err(e) => failed.push(format!("{id}: {e}")),
            }
        }
        self.refresh_versions_and_backends();
        self.sync_release_installed_flags();
        if failed.is_empty() {
            self.push_log(format!("[release] Uninstalled all {} backend(s)", ids.len()));
            self.push_toast(
                ToastKind::Success,
                "All Backends Removed",
                format!("Removed {} backend(s).", ids.len()),
                cx,
            );
        } else {
            let detail = failed.join("; ");
            self.push_log(format!("[release] Uninstall all failed: {detail}"));
            self.push_toast(
                ToastKind::Error,
                "Uninstall Failed",
                format!(
                    "Could not remove {} backend(s): {detail}",
                    failed.len()
                ),
                cx,
            );
        }
        cx.notify();
    }

    pub fn restart_server(&mut self, cx: &mut Context<Self>) {
        self.stop_server(cx);
        self.start_server(cx);
    }

    fn spawn_log_poller(&self, cx: &mut Context<Self>) {
        let runtime = self.server_runtime.clone();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                let alive = runtime.poll_alive();
                let mut keep_going = alive;
                let _ = this.update(cx, |app, cx| {
                    app.sync_runtime_state();
                    keep_going = app.server_running;
                    cx.notify();
                });
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn auto_detect_active_gguf(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(model_path) = self.active_model_path(cx) else {
            self.status_message = "No local model selected to inspect".into();
            cx.notify();
            return;
        };
        match gguf_parser::extract_model_parameters(Path::new(&model_path)) {
            Ok(params) => {
                if params.block_count > 0 {
                    let ngl = (params.block_count as f32).clamp(0.0, 99.0);
                    self.gpu_layers = ngl as u32;
                    self.ngl_slider
                        .update(cx, |s, cx| s.set_value(ngl, window, cx));
                }
                self.context_input.update(cx, |inp, cx| {
                    inp.set_value(params.recommended_context.to_string(), window, cx)
                });
                if let Some(t) = params.temperature {
                    self.temp_input
                        .update(cx, |inp, cx| inp.set_value(format!("{t:.2}"), window, cx));
                }
                if let Some(p) = params.top_p {
                    self.top_p_input
                        .update(cx, |inp, cx| inp.set_value(format!("{p:.2}"), window, cx));
                }
                if let Some(k) = params.top_k {
                    self.top_k_input
                        .update(cx, |inp, cx| inp.set_value(k.to_string(), window, cx));
                }
                if let Some(m) = params.min_p {
                    self.min_p_input
                        .update(cx, |inp, cx| inp.set_value(format!("{m:.2}"), window, cx));
                }
                if let Some(r) = params.repeat_penalty {
                    self.repeat_penalty_input
                        .update(cx, |inp, cx| inp.set_value(format!("{r:.2}"), window, cx));
                }
                self.enable_jinja = params.enable_jinja;
                if !params.mmproj_path.is_empty() {
                    self.mmproj_input.update(cx, |inp, cx| {
                        inp.set_value(params.mmproj_path.clone(), window, cx)
                    });
                }
                self.status_message = params.summary.clone().into();
                self.push_log(format!("[gguf] {}", params.summary));
                self.push_toast(
                    ToastKind::Success,
                    "GGUF Auto-Detected",
                    params.summary,
                    cx,
                );
            }
            Err(e) => {
                self.status_message = format!("GGUF inspect failed: {e}").into();
                self.push_log(format!("[error] GGUF inspect: {e}"));
                self.push_toast(ToastKind::Error, "GGUF Inspect Failed", e, cx);
            }
        }
        cx.notify();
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
                    match res {
                        Ok(info) => {
                            app.status_message = format!("Imported {}", info.name).into();
                            app.refresh_models_from_disk(cx);
                            app.sync_select_models(window, cx);
                        }
                        Err(e) => app.status_message = e.into(),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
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
                    let _ = settings::save_settings(&app.app_data_dir, &app.app_settings);
                    app.models_dir_input
                        .update(cx, |inp, cx| inp.set_value(dir_str, window, cx));
                    app.refresh_models_from_disk(cx);
                    app.sync_select_models(window, cx);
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
                    let _ = settings::save_settings(&app.app_data_dir, &app.app_settings);
                    app.appdata_dir_input.update(cx, |inp, cx| {
                        inp.set_value(app.app_settings.app_data_dir.clone(), window, cx)
                    });
                    app.refresh_models_from_disk(cx);
                    app.sync_select_models(window, cx);
                    app.refresh_versions_and_backends();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn run_troubleshoot_diagnostics(&mut self, cx: &mut Context<Self>) {
        let port: u16 = self.port_input.read(cx).value().trim().parse().unwrap_or(8080);
        let bin_dir = release_mgr::resolve_active_bin_dir(
            &self.app_data_dir,
            &self.app_settings.active_version,
            &self.app_settings.active_backend,
        );
        let lines = server_mgr::run_troubleshoot_checks(&self.app_data_dir, &bin_dir, port);
        self.troubleshoot_report = lines.iter().map(|s| SharedString::from(s.clone())).collect();
        for l in &lines {
            self.push_log(l.clone());
        }
        self.status_message = "Diagnostics finished (see report / Console Logs)".into();
        cx.notify();
    }

    fn spawn_download_poller(
        &self,
        shared: Arc<Mutex<Option<models_mgr::DownloadProgress>>>,
        finished: Arc<std::sync::atomic::AtomicBool>,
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
                        app.active_download = snap.clone();
                    }
                    cx.notify();
                });
                if snap.is_none() {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn fetch_hf_repo_async(&mut self, cx: &mut Context<Self>) {
        let repo = self.hf_repo_input.read(cx).value().to_string();
        self.hf_loading = true;
        self.status_message = format!("Fetching {repo}...").into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { models_mgr::fetch_hf_repo_ggufs(&repo) })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.hf_loading = false;
                match res {
                    Ok(files) => {
                        app.status_message = format!("Found {} GGUF files", files.len()).into();
                        app.hf_results = files
                            .into_iter()
                            .map(|f| HfModelFile {
                                filename: f.filename.into(),
                                quant: f.quant.into(),
                                size: f.size_formatted.into(),
                                download_url: f.download_url,
                            })
                            .collect();
                    }
                    Err(e) => {
                        app.status_message = e.clone().into();
                        app.push_log(format!("[hf] {e}"));
                        app.push_toast(ToastKind::Error, "Hugging Face Lookup Failed", e, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn download_model_async(
        &mut self,
        url: String,
        filename: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_download.is_some() {
            self.push_toast(
                ToastKind::Warning,
                "Download in Progress",
                "Please wait or cancel the active download first.",
                cx,
            );
            cx.notify();
            return;
        }
        let models_dir = PathBuf::from(&self.app_settings.models_dir);
        self.download_cancel.store(false, Ordering::SeqCst);
        let cancel = self.download_cancel.clone();
        let shared = Arc::new(Mutex::new(Some(models_mgr::DownloadProgress {
            filename: filename.clone(),
            downloaded: 0,
            total: 0,
            percentage: 0.0,
            speed_bps: 0.0,
            status: format!("Connecting to download {filename}..."),
        })));
        self.active_download = shared.lock().ok().and_then(|g| g.clone());
        self.status_message = format!("Starting download: {filename}").into();
        let finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.spawn_download_poller(shared.clone(), finished.clone(), cx);
        cx.notify();

        let shared_bg = shared.clone();
        cx.spawn_in(window, async move |this, cx| {
            let fname_done = filename.clone();
            let res = cx
                .background_executor()
                .spawn(async move {
                    models_mgr::download_model_with_progress(
                        &url,
                        &models_dir,
                        &filename,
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
                    Ok(_) => {
                        app.status_message = format!("Downloaded {fname_done}").into();
                        app.push_log(format!("[models] Downloaded {fname_done}"));
                        app.push_toast(
                            ToastKind::Success,
                            "Download Complete",
                            format!("{fname_done} is ready in your models folder."),
                            cx,
                        );
                        app.refresh_models_from_disk(cx);
                        app.sync_select_models(window, cx);
                    }
                    Err(e) => {
                        app.status_message = format!("Download failed: {e}").into();
                        app.push_log(format!("[error] Download {fname_done}: {e}"));
                        app.push_toast(ToastKind::Error, "Download Failed", e, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn fetch_releases_async(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.releases_loading = true;
        self.status_message = "Fetching GitHub llama.cpp releases...".into();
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
                .spawn(async move { release_mgr::fetch_github_releases(&active_tag) })
                .await;

            let _ = this.update_in(cx, |app, window, cx| {
                app.releases_loading = false;
                match res {
                    Ok(list) => {
                        app.status_message = format!("Loaded {} releases", list.len()).into();
                        let preferred = app.app_settings.active_backend.clone();
                        let mut new_entries = Vec::with_capacity(list.len());

                        for (row_idx, r) in list.into_iter().enumerate() {
                            let variants = release_mgr::available_variants_for_release(&r);
                            let default_pos = variants
                                .iter()
                                .position(|v| v == &preferred)
                                .unwrap_or(0);
                            let selected_variant = variants
                                .get(default_pos)
                                .cloned()
                                .unwrap_or_else(|| "cpu".into());
                            let labels: Vec<SharedString> = variants
                                .iter()
                                .map(|v| release_mgr::variant_dropdown_label(v).into())
                                .collect();

                            let sel = cx.new(|cx| {
                                SelectState::new(
                                    SearchableVec::new(labels),
                                    Some(IndexPath::default().row(default_pos)),
                                    window,
                                    cx,
                                )
                            });
                            let sub = cx.subscribe(
                                &sel,
                                move |this, _, ev: &SelectEvent<SearchableVec<SharedString>>, cx| {
                                    if let SelectEvent::Confirm(Some(lbl)) = ev {
                                        let v = release_mgr::variant_from_dropdown_label(lbl);
                                        if let Some(entry) = this.releases.get_mut(row_idx) {
                                            entry.selected_variant = v.to_string();
                                            entry.installed = this.installed_versions.iter().any(|iv| {
                                                iv.version == entry.tag && iv.variant == entry.selected_variant
                                            });
                                        }
                                        cx.notify();
                                    }
                                },
                            );
                            app._subscriptions.push(sub);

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
                        app.releases = new_entries;
                    }
                    Err(e) => {
                        app.status_message = e.clone().into();
                        app.push_log(format!("[releases] {e}"));
                        app.push_toast(ToastKind::Error, "Check Releases Failed", e, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn install_release_async(
        &mut self,
        release: release_mgr::ReleaseInfo,
        variant: String,
        cx: &mut Context<Self>,
    ) {
        if self.active_download.is_some() {
            self.push_toast(
                ToastKind::Warning,
                "Download in Progress",
                "Please wait or cancel the active download first.",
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
        self.status_message = format!("Installing {} ({variant})...", release.tag).into();
        let finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.spawn_download_poller(shared.clone(), finished.clone(), cx);
        cx.notify();

        let shared_bg = shared.clone();
        cx.spawn(async move |this, cx| {
            let v_clone = variant.clone();
            let res = cx
                .background_executor()
                .spawn(async move {
                    release_mgr::download_and_install_release(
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
            let _ = this.update(cx, |app, cx| {
                app.active_download = None;
                match res {
                    Ok(info) => {
                        app.app_settings.active_version = info.id.clone();
                        app.app_settings.active_backend = variant;
                        let _ = settings::save_settings(&app.app_data_dir, &app.app_settings);
                        app.refresh_versions_and_backends();
                        for r in &mut app.releases {
                            r.installed = app.installed_versions.iter().any(|iv| {
                                iv.version == r.tag && iv.variant == r.selected_variant
                            });
                        }
                        app.status_message = format!("Installed & activated {}", info.id).into();
                        app.push_log(format!("[releases] Installed {}", info.id));
                        app.push_toast(
                            ToastKind::Success,
                            "Runtime Installed",
                            format!("{} is installed and active.", info.id),
                            cx,
                        );
                    }
                    Err(e) => {
                        app.status_message = format!("Install failed: {e}").into();
                        app.push_log(format!("[error] Release install: {e}"));
                        app.push_toast(ToastKind::Error, "Install Failed", e, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_webui(&mut self, cx: &mut Context<Self>) {
        if !self.server_running {
            self.push_toast(
                ToastKind::Warning,
                "Server Not Running",
                "Start llama-server before opening the WebUI.",
                cx,
            );
            return;
        }

        let host = self.host_input.read(cx).value().to_string();
        let connect_host = if host.trim().is_empty() || host == "0.0.0.0" {
            "127.0.0.1"
        } else {
            host.as_str()
        };
        let port: u16 = self.port_input.read(cx).value().trim().parse().unwrap_or(8080);
        let url = format!("http://{connect_host}:{port}");

        match open_url_in_browser(&url) {
            Ok(()) => {
                self.push_log(format!("[ui] Opening llama.cpp WebUI at {url}"));
                self.push_toast(ToastKind::Info, "Opening WebUI", url, cx);
            }
            Err(e) => {
                self.push_log(format!("[error] Failed to open WebUI: {e}"));
                self.push_toast(ToastKind::Error, "Open WebUI Failed", e, cx);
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
