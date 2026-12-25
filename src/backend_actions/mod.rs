use std::path::Path;
use std::sync::{Arc, Mutex, atomic::Ordering};
use std::time::Duration;

use gpui_kit::{App, Context};

use crate::LlamaManagerApp;
use crate::backend::{download, log_parse, models_mgr};

use crate::models::LocalModel;

mod config;
mod models;
mod profiles;
mod releases;
mod server;
mod updater;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModelsScanCompletion {
    KeepSelection,
    LoadActiveConfig,
    SelectActiveAndLoad,
}

pub(crate) fn default_model_display_name(default_model: &str) -> &str {
    Path::new(default_model)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(default_model)
}

impl LlamaManagerApp {
    pub fn selected_model_path(&self) -> Option<&str> {
        self.profile_session.model_path()
    }

    pub fn model_profiles(&self) -> Option<&crate::backend::profiles::ModelProfiles> {
        self.profile_session.profiles()
    }

    fn profile_normalize_options(&self, cx: &App) -> crate::backend::profiles::NormalizeOptions {
        crate::backend::profiles::NormalizeOptions {
            models_dir: self.models_dir_input.read(cx).value().to_string(),
            cores: self.hw_info.cores,
            max_threads: self.hw_info.threads,
        }
    }

    pub fn active_model_path(&self, cx: &App) -> Option<String> {
        if let Some(path) = self.profile_session.model_path()
            && self.local_models.iter().any(|m| m.path == path)
        {
            return Some(path.to_string());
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
        let path = self.profile_session.model_path()?;
        self.local_models.iter().find(|m| m.path == path)
    }

    pub fn instance(&self, id: u64) -> Option<&crate::backend::server::ServerInstance> {
        self.supervisor.instance(id)
    }

    pub fn selected(&self) -> Option<&crate::backend::server::ServerInstance> {
        self.selected_instance.and_then(|id| self.instance(id))
    }

    pub fn used_ports(&self) -> Vec<u16> {
        self.supervisor.used_ports()
    }

    pub fn launcher_profile(&self, cx: &App) -> crate::backend::server::Profile {
        crate::backend::server::Profile::from_label(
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
    pub fn launcher_plan(&self, cx: &App) -> crate::backend::server::LauncherPlan {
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
        crate::backend::server::LauncherPlan {
            profile,
            context_size: cfg.context_size.max(1) as u32,
            kv_type: cfg.cache_type_k.clone(),
            gpu,
            port: crate::backend::server::next_port_candidate(cfg.port, &self.used_ports()),
            estimate,
            free,
            fits,
        }
    }
}

impl LlamaManagerApp {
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
