use std::time::Duration;

use gpui_kit::{Context, ParentElement as _, Styled as _, Window, px};

use super::open_url_in_browser;
use crate::LlamaManagerApp;
use crate::backend::{log_parse, release, server};
use gpui_kit::component::{
    WindowExt as _,
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::{DialogAction, DialogClose, DialogEntrance, DialogFooter},
};

use crate::models::ToastKind;

impl LlamaManagerApp {
    /// Pushes the current llama-server PIDs to the hardware sampler so PDH can
    /// attribute dedicated VRAM to this app only.
    fn sync_instance_pids(&self) {
        if let Ok(mut slot) = self.llama_pids.lock() {
            *slot = self.supervisor.pids();
        }
    }

    /// UI-thread tick: refreshes logs, parsed memory, health phase, metrics and
    /// chart history for every instance.
    pub fn sync_instances(&mut self) -> bool {
        let changed = self.supervisor.tick(&self.log_store);
        self.sync_instance_pids();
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
                    if logs_changed || (changed && !app.supervisor.is_empty()) {
                        cx.notify();
                    }
                });
            }
        })
        .detach();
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
                .spawn(async move { server::list_devices(&bin_dir) })
                .await;
            let _ = this.update_in(cx, |app, _, cx| {
                app.apply_gpu_devices(devices, cx);
            });
        })
        .detach();
    }

    fn apply_gpu_devices(&mut self, devices: Vec<server::GpuDevice>, cx: &mut Context<Self>) {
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
        let cfg = self.collect_server_config(cx);
        match server::Supervisor::preflight(&cfg, self.lan_start_pending) {
            server::PreflightOutcome::Blocked {
                title,
                message,
                log,
                warning,
            } => {
                if let Some(line) = log {
                    self.push_log(line);
                }
                let kind = if warning {
                    ToastKind::Warning
                } else {
                    ToastKind::Error
                };
                self.push_toast(kind, title, message, window, cx);
                cx.notify();
                return;
            }
            server::PreflightOutcome::LanConfirmationRequired { message } => {
                self.confirm_lan_start(message, window, cx);
                return;
            }
            server::PreflightOutcome::Ready => {}
        }
        self.lan_start_pending = false;
        if let Err(e) = self.profile_session.save(&cfg) {
            self.push_log(format!("[error] Save config failed: {e}"));
            self.push_toast(ToastKind::Error, "Save Failed", e.to_string(), window, cx);
            cx.notify();
            return;
        }

        let gpu = self.pick_gpu();
        let bin_dir = release::resolve_active_bin_dir(
            &self.app_data_dir,
            &self.app_settings.active_version,
            &self.app_settings.active_backend,
        );
        let outcome = self.supervisor.start(
            &self.log_store,
            server::StartRequest {
                bin_dir,
                config: cfg.clone(),
                profile,
                gpu,
                params: self.launcher_model_params.clone(),
                size: self.launcher_model_size,
                free_vram: self.free_vram_for(gpu),
            },
        );
        match outcome {
            server::StartOutcome::Started(started) => {
                for warning in &started.warnings {
                    let server::LaunchWarning::VramExceeds { needed, free } = warning;
                    self.push_toast(
                        ToastKind::Warning,
                        "VRAM Estimate Exceeds Free Memory",
                        format!(
                            "Needs about {} but only {} free. The server will still start.",
                            log_parse::format_bytes(*needed),
                            log_parse::format_bytes(*free)
                        ),
                        window,
                        cx,
                    );
                }
                self.push_log(format!(
                    "[runtime] Started {} on {}:{}",
                    started.short_name, cfg.host, started.port
                ));
                self.selected_instance = Some(started.id);
                self.show_launcher = false;
                self.supervisor.spawn_poller(started.id);
                self.sync_instance_pids();
                self.push_toast(
                    ToastKind::Success,
                    "Server Starting",
                    format!("Loading model on port {}.", started.port),
                    window,
                    cx,
                );
            }
            server::StartOutcome::Failed(e) => {
                self.push_log(format!("[error] {e}"));
                self.push_toast(ToastKind::Error, "Start Server Failed", e, window, cx);
            }
        }
        cx.notify();
    }

    pub fn stop_instance(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(stopped) = self.supervisor.stop(id) else {
            return;
        };
        self.push_log(format!(
            "[runtime] Stopped {} (port {})",
            stopped.short_name, stopped.port
        ));
        if self.selected_instance == Some(id) {
            self.selected_instance = self.supervisor.instances().last().map(|i| i.id);
        }
        if self.supervisor.is_empty() {
            self.selected_instance = None;
            self.show_launcher = true;
        }
        self.sync_instance_pids();
        self.push_toast(
            ToastKind::Info,
            "Server Stopped",
            format!("{} stopped.", stopped.short_name),
            window,
            cx,
        );
        cx.notify();
    }

    pub fn stop_all_instances(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.supervisor.stop_all();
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
        self.supervisor.mark_test_pending(id);
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { server::test_request(&host, port) })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                app.supervisor.complete_test_request(id, &result);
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
}

impl LlamaManagerApp {
    /// True when the given installed backend directory is the one the running
    /// server was launched from.
    pub fn confirm_lan_start(
        &mut self,
        message: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.lan_start_pending = true;
        self.push_log(format!("[warn] {message}"));
        let weak = cx.weak_entity();
        let margin_top = px(((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak_ok = weak.clone();
            let weak_cancel = weak.clone();
            alert
                .entrance(DialogEntrance::FadeSlide)
                .margin_top(margin_top)
                .title("Start server on LAN?")
                .description(message.clone())
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new()
                                .trigger(|button| button.cursor_pointer().label("Cancel")),
                        )
                        .child(
                            DialogAction::new().child(
                                Button::new("lan-bind-confirm")
                                    .label("Start on LAN")
                                    .cursor_pointer()
                                    .with_variant(ButtonVariant::Danger),
                            ),
                        ),
                )
                .on_cancel(move |_, _, cx| {
                    if let Some(entity) = weak_cancel.upgrade() {
                        entity.update(cx, |this, cx| {
                            this.lan_start_pending = false;
                            cx.notify();
                        });
                    }
                    true
                })
                .on_ok(move |_, window, cx| {
                    if let Some(entity) = weak_ok.upgrade() {
                        entity.update(cx, |this, cx| {
                            this.lan_start_pending = true;
                            this.start_instance(window, cx);
                        });
                    }
                    true
                })
        });
        cx.notify();
    }

    pub fn confirm_stop_all_instances(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.supervisor.len();
        if count == 0 {
            return;
        }
        let any_generating = self
            .supervisor
            .instances()
            .iter()
            .any(|i| i.is_generating());
        if count == 1 && !any_generating {
            self.stop_all_instances(window, cx);
            return;
        }
        let weak = cx.weak_entity();
        let description = if any_generating {
            format!("Stop {count} running server(s)? Active generation will be interrupted.")
        } else {
            format!("Stop all {count} running servers?")
        };
        let margin_top = px(((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak = weak.clone();
            alert
                .entrance(DialogEntrance::FadeSlide)
                .margin_top(margin_top)
                .title(format!("Stop {count} servers?"))
                .description(description.clone())
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new()
                                .trigger(|button| button.cursor_pointer().label("Cancel")),
                        )
                        .child(
                            DialogAction::new().child(
                                Button::new("stop-all-confirm")
                                    .label("Stop all")
                                    .cursor_pointer()
                                    .with_variant(ButtonVariant::Danger),
                            ),
                        ),
                )
                .on_ok(move |_, window, cx| {
                    if let Some(entity) = weak.upgrade() {
                        entity.update(cx, |this, cx| this.stop_all_instances(window, cx));
                    }
                    true
                })
        });
    }
}

impl LlamaManagerApp {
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
        let host = server::connect_host(&server.host).to_string();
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
