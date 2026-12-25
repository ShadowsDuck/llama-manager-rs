use std::path::Path;
use std::sync::{Arc, Mutex, atomic::Ordering};

use gpui_kit::AppContext as _;
use gpui_kit::component::IndexPath;
use gpui_kit::component::select::{SearchableVec, SelectEvent, SelectState};
use gpui_kit::{Context, ParentElement as _, SharedString, Styled as _, Window, px};

use crate::LlamaManagerApp;
use crate::backend::{download, models_mgr, release};
use gpui_kit::component::{
    WindowExt as _,
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::{DialogAction, DialogClose, DialogEntrance, DialogFooter},
};

use crate::models::{InstalledVersion, ReleaseEntry, ToastKind};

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
}

impl LlamaManagerApp {
    fn instances_using_backend(&self, target_dir: &Path) -> Vec<u64> {
        let mut matched = Vec::new();
        let mut any_reported_bin = false;
        for instance in self.supervisor.instances() {
            if let Some(bin_dir) = instance.runtime.running_bin_dir() {
                any_reported_bin = true;
                if same_dir(&bin_dir, target_dir) {
                    matched.push(instance.id);
                }
            }
        }
        if !any_reported_bin && !self.supervisor.is_empty() {
            let resolved = release::resolve_active_bin_dir(
                &self.app_data_dir,
                &self.app_settings.active_version,
                &self.app_settings.active_backend,
            );
            if same_dir(&resolved, target_dir) {
                matched.extend(self.supervisor.instances().iter().map(|i| i.id));
            }
        }
        matched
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
        let in_use_ids = self.instances_using_backend(&target_dir);
        if !in_use_ids.is_empty() {
            self.push_log(format!(
                "[release] Stopping {} server instance(s) before uninstalling {id}",
                in_use_ids.len()
            ));
            for instance_id in in_use_ids {
                self.stop_instance(instance_id, window, cx);
            }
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
        if !self.supervisor.is_empty() {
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
                .entrance(DialogEntrance::FadeSlide)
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
                .entrance(DialogEntrance::FadeSlide)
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
}

impl LlamaManagerApp {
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
}
