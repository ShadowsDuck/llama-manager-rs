use gpui_kit::{Context, ParentElement as _, Styled as _, Window, div, px};

use crate::LlamaManagerApp;
use crate::backend::profiles;
use gpui_kit::component::{
    Sizable as _, WindowExt as _,
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::{DialogAction, DialogClose, DialogEntrance, DialogFooter},
};

use crate::models::ToastKind;

impl LlamaManagerApp {
    pub fn switch_model_profile(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .profile_session
            .profiles()
            .is_none_or(|set| set.active_id == id)
        {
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
        let options = self.profile_normalize_options(cx);
        let cfg = match self.profile_session.switch_profile(id, &options) {
            Ok(Some(cfg)) => cfg,
            Ok(None) => return,
            Err(e) => {
                self.push_toast(
                    ToastKind::Error,
                    "Switch Profile Failed",
                    e.to_string(),
                    window,
                    cx,
                );
                return;
            }
        };
        let profile_name = self
            .profile_session
            .profiles()
            .map(|set| set.active_profile().name.clone())
            .unwrap_or_default();
        self.apply_server_config_to_ui(&cfg, window, cx);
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
        if self.profile_session.profiles().is_none() {
            self.push_toast(
                ToastKind::Warning,
                "No Profile Loaded",
                "Select a model before creating a profile.",
                window,
                cx,
            );
            return false;
        }
        let cfg = self.collect_server_config(cx);
        let created = match self.profile_session.create_profile(name, &cfg) {
            Ok(profile) => profile,
            Err(profiles::ProfileSessionError::Validation(e)) => {
                self.push_toast(ToastKind::Error, "Invalid Profile Name", e, window, cx);
                return false;
            }
            Err(e) => {
                self.push_toast(
                    ToastKind::Error,
                    "Profile Save Failed",
                    e.to_string(),
                    window,
                    cx,
                );
                return false;
            }
        };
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
        if self.profile_session.profiles().is_none() {
            return false;
        }
        match self.profile_session.rename_profile(id, name) {
            Ok(()) => {}
            Err(profiles::ProfileSessionError::Validation(e)) => {
                self.push_toast(ToastKind::Error, "Invalid Profile Name", e, window, cx);
                return false;
            }
            Err(e) => {
                self.push_toast(
                    ToastKind::Error,
                    "Profile Save Failed",
                    e.to_string(),
                    window,
                    cx,
                );
                return false;
            }
        }
        cx.notify();
        true
    }

    pub fn delete_model_profile(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(was_active) = self
            .profile_session
            .profiles()
            .map(|set| set.active_id == id)
        else {
            return;
        };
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
        let options = self.profile_normalize_options(cx);
        match self.profile_session.delete_profile(id, &options) {
            Ok(Some(cfg)) => self.apply_server_config_to_ui(&cfg, window, cx),
            Ok(None) => {}
            Err(e) => {
                self.push_toast(
                    ToastKind::Error,
                    "Delete Profile Failed",
                    e.to_string(),
                    window,
                    cx,
                );
                return;
            }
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
            .profile_session
            .profiles()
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
                .entrance(DialogEntrance::FadeSlide)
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
        if self.profile_session.profiles().is_none() {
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
                .entrance(DialogEntrance::FadeSlide)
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
            .profile_session
            .profiles()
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
                .entrance(DialogEntrance::FadeSlide)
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
}
