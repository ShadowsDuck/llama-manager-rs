use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use gpui_kit::{Context, ParentElement as _, Styled as _, Window, px};

use super::open_url_in_browser;
use crate::LlamaManagerApp;
use crate::backend::{download, models_mgr, settings, updater};
use gpui_kit::component::{
    WindowExt as _,
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::{DialogAction, DialogClose, DialogEntrance, DialogFooter},
};

use crate::models::ToastKind;

impl LlamaManagerApp {
    pub fn init_update_runtime(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if updater::updates_supported() {
            let mut state = updater::UpdaterStateFile::load(&self.bootstrap_dir);
            let old_exists = self
                .app_exe_path
                .as_ref()
                .is_some_and(|exe_path| updater::old_executable_path(exe_path).exists());
            let decision = updater::startup_update_decision(
                updater::current_version(),
                state.last_run_version.as_deref(),
                old_exists,
            );
            if decision.show_toast {
                self.post_update_version = Some(updater::current_version_label());
            }
            if decision.save_current {
                state.last_run_version = Some(updater::current_version().to_string());
                if let Err(error) = state.save(&self.bootstrap_dir) {
                    self.push_log(format!(
                        "[warn] [update] Failed to save updater state: {error}"
                    ));
                }
            }
        }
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
        let bootstrap_dir = self.bootstrap_dir.clone();
        cx.spawn_in(window, async move |this, cx| {
            let (result, save_error) = cx
                .background_executor()
                .spawn(async move {
                    let mut state = updater::UpdaterStateFile::load(&bootstrap_dir);
                    let before = state.clone();
                    let result = updater::check_for_update_with_state(
                        &mut state,
                        updater::current_version(),
                        updater::LATEST_RELEASE_REDIRECT_URL,
                        updater::LATEST_RELEASE_URL,
                        updater::now_unix_secs(),
                    );
                    let save_error = if state != before {
                        state.save(&bootstrap_dir).err()
                    } else {
                        None
                    };
                    (result, save_error)
                })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                if let Some(error) = save_error {
                    app.push_log(format!(
                        "[warn] [update] Failed to save updater state: {error}"
                    ));
                }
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
        let bootstrap_dir = self.bootstrap_dir.clone();
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let started = std::time::Instant::now();
                    updater::download_and_stage_update_with_state(
                        &bootstrap_dir,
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
        let Some(action) = updater::primary_action(&self.update_state.phase) else {
            return;
        };
        match action {
            updater::PrimaryAction::CheckForUpdates | updater::PrimaryAction::UpToDate => {
                self.check_for_updates_async(window, cx)
            }
            updater::PrimaryAction::Download => self.download_update_async(window, cx),
            updater::PrimaryAction::Install => self.restart_to_update(window, cx),
            updater::PrimaryAction::Checking | updater::PrimaryAction::Downloading => {}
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
        let running = self.supervisor.len();
        if running == 0 {
            self.perform_restart_update(window, cx);
            return;
        }
        let weak = cx.weak_entity();
        let description = if running == 1 {
            "1 server is running. Installing stops it and applies the update.".to_string()
        } else {
            format!("{running} servers are running. Installing stops them and applies the update.")
        };
        let margin_top = px(((window.viewport_size().height.as_f32() - 160.) / 2.).max(16.));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak = weak.clone();
            alert
                .entrance(DialogEntrance::FadeSlide)
                .margin_top(margin_top)
                .title("Install update")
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
                                    .label("Install")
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
            self.push_toast(ToastKind::Error, "Install Failed", message, window, cx);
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
                self.push_toast(ToastKind::Error, "Install Failed", message, window, cx);
                cx.notify();
            }
        }
    }

    pub fn open_update_release_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let url = self
            .update_state
            .phase
            .release_page_url()
            .unwrap_or(updater::RELEASES_PAGE_URL)
            .to_string();
        self.open_update_url(url, window, cx);
    }

    pub fn open_post_update_release_page(
        &mut self,
        version: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let url = updater::release_tag_url(version);
        self.open_update_url(url, window, cx);
    }

    fn open_update_url(&mut self, url: String, window: &mut Window, cx: &mut Context<Self>) {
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
}
