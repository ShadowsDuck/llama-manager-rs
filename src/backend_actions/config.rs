use std::path::Path;

use gpui_kit::component::IndexPath;
use gpui_kit::{App, Context, Window};

use crate::LlamaManagerApp;
use crate::backend::server::ServerConfig;
use crate::backend::{gguf_parser, hardware, profiles, server};

use crate::models::{ExecMode, Tab, ToastKind};

impl LlamaManagerApp {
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
        if let Some(snapshot) = self.profile_session.baseline()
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
        self.gpu_layers = cfg.gpu_layers.clamp(0, server::GPU_LAYERS_MAX) as u32;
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
        let generation = self.profile_session.begin_load(&model_path);
        let app_data_dir = self.app_data_dir.clone();
        let bg_path = model_path.clone();
        cx.spawn_in(window, async move |this, cx| {
            let (set, raw_cfg, size, params) = cx
                .background_executor()
                .spawn(async move {
                    let set = profiles::load_model_profiles(&app_data_dir, Path::new(&bg_path));
                    let cfg = set.active_config();
                    let size = std::fs::metadata(&bg_path).ok().map(|m| m.len());
                    let params = gguf_parser::extract_model_parameters(Path::new(&bg_path)).ok();
                    (set, cfg, size, params)
                })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                let options = app.profile_normalize_options(cx);
                let Some(cfg) = app.profile_session.complete_load(
                    generation,
                    &model_path,
                    set,
                    &raw_cfg,
                    &options,
                ) else {
                    return;
                };
                app.launcher_model_size = size;
                app.launcher_model_params = params;
                let profile_name = app
                    .profile_session
                    .profiles()
                    .map(|set| set.active_profile().name.clone())
                    .unwrap_or_default();
                app.apply_server_config_to_ui(&cfg, window, cx);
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
}

impl LlamaManagerApp {
    /// Deep link used by Overview and the catalog Configure action: open the
    /// unified Models page with the settings panel showing `path`.
    pub fn open_model_settings(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.select_model_by_path(path, window, cx);
        if self.selected_model_path() == Some(path) {
            self.active_tab = Tab::Models;
        }
        cx.notify();
    }

    pub fn is_config_dirty(&self, cx: &App) -> bool {
        self.profile_session
            .is_dirty(&self.collect_server_config(cx))
    }

    pub fn reset_model_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(snapshot) = self.profile_session.reset_config() {
            self.apply_server_config_to_ui(&snapshot, window, cx);
        }
        cx.notify();
    }
}

impl LlamaManagerApp {
    pub fn save_current_model_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cfg = self.collect_server_config(cx);
        if cfg.model_path.is_empty() {
            self.push_log("[warn] No model selected; configuration not written to disk.");
            cx.notify();
            return;
        }
        match self.profile_session.save(&cfg) {
            Ok(()) => {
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
                self.push_toast(ToastKind::Error, "Save Failed", e.to_string(), window, cx);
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
}
