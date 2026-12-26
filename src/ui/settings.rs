use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Sizable as _, button::ButtonVariants as _, h_flex, v_flex,
};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::backend::updater::{self, UpdateStatusTone};
use crate::backend_actions::default_model_display_name;
use crate::ui::theme::{border_subtle, info, negative_text, warning};
use crate::ui::{surface_card, surface_header};

impl LlamaManagerApp {
    pub fn render_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let update_foreground = theme.foreground;
        let update_muted = theme.muted_foreground;

        let version_line = format!(
            "{} {}",
            updater::APP_DISPLAY_NAME,
            updater::current_version()
        );
        let updates_supported = updater::updates_supported();
        let update_action = updater::primary_action(&self.update_state.phase).map(|action| {
            let disabled = !updates_supported || action.is_disabled();
            (action.label(), disabled)
        });
        let update_error_url = self
            .update_state
            .phase
            .release_page_url()
            .map(str::to_string);
        let platform_note = if !cfg!(target_os = "windows") {
            Some("App updates are Windows-only for now.")
        } else if cfg!(debug_assertions) {
            Some("Installation is disabled in debug builds.")
        } else {
            None
        };
        let update_status = self.update_state.status_summary().map(|summary| {
            let color = match summary.tone {
                UpdateStatusTone::Muted => theme.muted_foreground,
                UpdateStatusTone::Foreground => theme.foreground,
                UpdateStatusTone::Info => info(),
                UpdateStatusTone::Warning => warning(),
                UpdateStatusTone::Error => negative_text(),
            };
            (summary.text, color)
        });
        let auto_update_weak = cx.weak_entity();

        let default_model = self.app_settings.default_model.clone();
        let settings_file_path = self
            .bootstrap_dir
            .join("settings.json")
            .display()
            .to_string();
        let portable_mode = self.bootstrap_dir.join(".portable").exists();
        let models_dir_display = self.models_dir_input.read(cx).value().to_string();
        let appdata_dir_display = self.appdata_dir_input.read(cx).value().to_string();
        let default_missing = !self.models_loading
            && !default_model.is_empty()
            && !self
                .local_models
                .iter()
                .any(|m| m.matches_default(&default_model));
        v_flex()
            .w_full()
            .min_w_0()
            .gap(px(16.))
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Models directory & default model",
                        "Configure where local GGUF models are stored and scanned on disk.",
                        LucideIcon::Layers,
                        None,
                        cx,
                    ))
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(6.))
                            .child(div().text_xs().font_medium().child("Models directory"))
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap(px(8.))
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .h_8()
                                            .pl(px(10.))
                                            .pr(px(4.))
                                            .gap(px(6.))
                                            .items_center()
                                            .rounded(crate::ui::theme::RADIUS_FIELD)
                                            .bg(crate::ui::theme::bg_input())
                                            .border_1()
                                            .border_color(border_subtle())
                                            .child(
                                                div()
                                                    .id("settings-models-dir-path")
                                                    .role(Role::Label)
                                                    .aria_label(models_dir_display.clone())
                                                    .test_support()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .font_family("Consolas")
                                                    .text_xs()
                                                    .text_color(theme.foreground)
                                                    .truncate()
                                                    .tooltip({
                                                        let full = models_dir_display.clone();
                                                        move |window, cx| {
                                                            let text = gpui_kit::SharedString::from(full.clone());
                                                            gpui_kit::component::tooltip::Tooltip::element(
                                                                move |_, _| div().child(text.clone()),
                                                            )
                                                            .build(window, cx)
                                                        }
                                                    })
                                                    .child(models_dir_display.clone()),
                                            )
                                            .child(
                                                crate::ui::btn("copy-models-dir")
                                                    .xsmall()
                                                    .ghost()
                                                    .icon(LucideIcon::Copy)
                                                    .tooltip("Copy path")
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        cx.write_to_clipboard(
                                                            gpui_kit::ClipboardItem::new_string(
                                                                models_dir_display.clone(),
                                                            ),
                                                        );
                                                        this.push_toast(
                                                            crate::models::ToastKind::Info,
                                                            "Path copied",
                                                            models_dir_display.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    })),
                                            ),
                                    )
                                    .child(
                                        crate::ui::btn("browse-models-dir")
                                            .label("Browse")
                                            .icon(LucideIcon::FolderInput)
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.browse_models_dir_async(window, cx);
                                            })),
                                    )
                                    .child(
                                        crate::ui::btn("open-models-dir")
                                            .label("Explorer")
                                            .icon(LucideIcon::Folder)
                                            .on_click(cx.listener(|this, _, _, _| {
                                                let dir = this.app_settings.models_dir.clone();
                                                let _ = crate::backend::cmd_exec::open_folder(&dir);
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(6.))
                            .child(div().text_xs().font_medium().child("Default model"))
                            .child(crate::ui::clean_select(&self.default_model_select, false, window, cx))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child("Model automatically pre-selected when the application opens."),
                            )
                            .when(default_missing, |el| {
                                let warning_text = format!(
                                    "\"{}\" is missing from disk. It stays as the startup default until you choose another model.",
                                    default_model_display_name(&default_model)
                                );
                                el.child(
                                    div()
                                        .id("settings-default-model-missing")
                                        .role(Role::Paragraph)
                                        .aria_label(warning_text.clone())
                                        .test_support()
                                        .text_xs()
                                        .text_color(warning())
                                        .child(warning_text),
                                )
                            }),
                    ),
            )
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "App data directory",
                        "Location of installed backend binaries, downloads, logs, and per-model profiles.",
                        LucideIcon::HardDrive,
                        None,
                        cx,
                    ))
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(6.))
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap(px(8.))
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .h_8()
                                            .pl(px(10.))
                                            .pr(px(4.))
                                            .gap(px(6.))
                                            .items_center()
                                            .rounded(crate::ui::theme::RADIUS_FIELD)
                                            .bg(crate::ui::theme::bg_input())
                                            .border_1()
                                            .border_color(border_subtle())
                                            .child(
                                                div()
                                                    .id("settings-appdata-dir-path")
                                                    .role(Role::Label)
                                                    .aria_label(appdata_dir_display.clone())
                                                    .test_support()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .font_family("Consolas")
                                                    .text_xs()
                                                    .text_color(theme.foreground)
                                                    .truncate()
                                                    .tooltip({
                                                        let full = appdata_dir_display.clone();
                                                        move |window, cx| {
                                                            let text = gpui_kit::SharedString::from(full.clone());
                                                            gpui_kit::component::tooltip::Tooltip::element(
                                                                move |_, _| div().child(text.clone()),
                                                            )
                                                            .build(window, cx)
                                                        }
                                                    })
                                                    .child(appdata_dir_display.clone()),
                                            )
                                            .child(
                                                crate::ui::btn("copy-appdata-dir")
                                                    .xsmall()
                                                    .ghost()
                                                    .icon(LucideIcon::Copy)
                                                    .tooltip("Copy path")
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        cx.write_to_clipboard(
                                                            gpui_kit::ClipboardItem::new_string(
                                                                appdata_dir_display.clone(),
                                                            ),
                                                        );
                                                        this.push_toast(
                                                            crate::models::ToastKind::Info,
                                                            "Path copied",
                                                            appdata_dir_display.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    })),
                                            ),
                                    )
                                    .child(
                                        crate::ui::btn("browse-appdata-dir")
                                            .label("Browse")
                                            .icon(LucideIcon::FolderInput)
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.browse_appdata_dir_async(window, cx);
                                            })),
                                    )
                                    .child(
                                        crate::ui::btn("open-appdata-dir")
                                            .label("Explorer")
                                            .icon(LucideIcon::Folder)
                                            .on_click(cx.listener(|this, _, _, _| {
                                                let dir = this.app_data_dir.to_string_lossy().to_string();
                                                let _ = crate::backend::cmd_exec::open_folder(&dir);
                                            })),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .pt(px(8.))
                                    .border_t_1()
                                    .border_color(border_subtle())
                                    .gap(px(8.))
                                    .items_center()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child("Settings file:"),
                                    )
                                    .child(
                                        div()
                                            .id("settings-file-path")
                                            .role(Role::Label)
                                            .aria_label(settings_file_path.clone())
                                            .test_support()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .font_family("Consolas")
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .tooltip({
                                                let full = settings_file_path.clone();
                                                move |window, cx| {
                                                    let text = gpui_kit::SharedString::from(full.clone());
                                                    gpui_kit::component::tooltip::Tooltip::element(
                                                        move |_, _| div().child(text.clone()),
                                                    )
                                                    .build(window, cx)
                                                }
                                            })
                                            .child(settings_file_path),
                                    )
                                    .when(portable_mode, |el| {
                                        el.child(crate::ui::info_badge("Portable mode"))
                                    }),
                            ),
                    ),
            )
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Updates",
                        "Version and update controls.",
                        LucideIcon::RefreshCw,
                        None,
                        cx,
                    ))
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(10.))
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.))
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .id("settings-version-line")
                                                    .role(Role::Label)
                                                    .aria_label(version_line.clone())
                                                    .test_support()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(update_foreground)
                                                    .child(version_line),
                                            )
                                            .when_some(platform_note, |el, note| {
                                                el.child(
                                                    div()
                                                        .id("settings-platform-note")
                                                        .role(Role::Label)
                                                        .aria_label(note)
                                                        .test_support()
                                                        .text_xs()
                                                        .text_color(update_muted)
                                                        .child(note),
                                                )
                                            })
                                            .when_some(update_status, |el, (text, color)| {
                                                el.child(
                                                    div()
                                                        .id("settings-update-status")
                                                        .role(Role::Status)
                                                        .aria_label(text.clone())
                                                        .test_support()
                                                        .text_xs()
                                                        .text_color(color)
                                                        .child(text),
                                                )
                                            }),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_shrink_0()
                                            .gap(px(8.))
                                            .items_center()
                                            .when_some(
                                                update_action,
                                                |el, (label, disabled)| {
                                                    el.child(
                                                        crate::ui::btn("updates-primary-action")
                                                            .primary()
                                                            .label(label)
                                                            .disabled(disabled)
                                                            .on_click(cx.listener(
                                                                |this, _, window, cx| {
                                                                    this.on_update_primary_click(
                                                                        window, cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                },
                                            )
                                            .when_some(update_error_url, |el, _| {
                                                el.child(
                                                    crate::ui::btn("updates-open-release-page")
                                                        .label("Open release page")
                                                        .icon(LucideIcon::ExternalLink)
                                                        .on_click(cx.listener(|this, _, window, cx| {
                                                            this.open_update_release_page(window, cx);
                                                        })),
                                                )
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(px(1.))
                                    .bg(border_subtle()),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .justify_between()
                                    .items_center()
                                    .gap(px(12.))
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_medium()
                                                    .text_color(update_foreground)
                                                    .child("Auto-update"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(update_muted)
                                                    .child("Checks on launch and daily, then stages verified releases without restarting."),
                                            ),
                                    )
                                    .child(crate::ui::clean_switch_disableable(
                                        "settings-auto-update",
                                        self.app_settings.auto_update,
                                        move |checked, window, cx| {
                                            if let Some(entity) = auto_update_weak.upgrade() {
                                                entity.update(cx, |this, cx| {
                                                    this.set_auto_update(*checked, window, cx);
                                                });
                                            }
                                        },
                                        window,
                                        cx,
                                        false,
                                    )),
                            ),
                    ),
            )
    }
}
