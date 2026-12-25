use std::path::{Path, PathBuf};

use gpui_kit::component::IndexPath;
use gpui_kit::component::input::InputState;
use gpui_kit::component::select::SearchableVec;
use gpui_kit::{Context, Entity, ParentElement as _, SharedString, Styled as _, Window, px};

use crate::LlamaManagerApp;
use crate::backend::{gguf_parser, models_mgr, server, settings};
use gpui_kit::component::{
    WindowExt as _,
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::{DialogAction, DialogClose, DialogEntrance, DialogFooter},
};

use crate::models::{LocalModel, ToastKind};

use super::{ModelsScanCompletion, default_model_display_name};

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
                let selected_path = app.profile_session.model_path().map(str::to_string);
                app.local_models =
                    build_local_models(disk_models, &default_model, selected_path.as_deref());
                app.sync_models_table(cx);
                app.sync_select_models(window, cx);
                let selection = scan_selection(selected_path.as_deref(), &app.local_models);
                let reload = match selection {
                    ScanSelection::Keep => false,
                    ScanSelection::Fallback(path) => {
                        app.profile_session.select_path(Some(path));
                        true
                    }
                    ScanSelection::Clear => {
                        app.profile_session.select_path(None);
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
}

impl LlamaManagerApp {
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
        self.profile_session.select_path(Some(path.to_string()));
        self.model_select.update(cx, |sel, cx| {
            sel.set_selected_index(Some(IndexPath::default().row(idx)), window, cx);
        });
        self.load_active_model_config(window, cx);
        cx.notify();
    }
}

impl LlamaManagerApp {
    /// Running state of one model, derived from live instances by path.
    pub fn model_status_label(&self, path: &str) -> String {
        let matching: Vec<&server::ServerInstance> = self
            .supervisor
            .instances()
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
        if self
            .supervisor
            .instances()
            .iter()
            .any(|i| i.model_path == path)
        {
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
                let was_selected = self.selected_model_path() == Some(path);
                if was_selected {
                    self.profile_session.clear();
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
        if self
            .supervisor
            .instances()
            .iter()
            .any(|i| i.model_path == path)
        {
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
                .entrance(DialogEntrance::FadeSlide)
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
}

impl LlamaManagerApp {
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
                                .clamp(0.0, server::GPU_LAYERS_MAX as f32);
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
