use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{ActiveTheme, Sizable as _, button::ButtonVariants as _, h_flex, v_flex};
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::backend_actions::default_model_display_name;
use crate::ui::theme::{bg_input, border_subtle, primary, warning};
use crate::ui::{accent_badge, neutral_badge, success_badge, surface_card, surface_header};

impl LlamaManagerApp {
    pub fn render_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let active_backend_name = self
            .backends
            .iter()
            .find(|b| b.active)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| "None".into());

        let diag_lines = self.troubleshoot_report.clone();
        let default_model = self.app_settings.default_model.clone();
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
            .when(!diag_lines.is_empty(), |col| {
                col.child(crate::ui::troubleshoot_report_card(
                    &diag_lines,
                    cx.listener(|this, _, _, cx| {
                        this.troubleshoot_report.clear();
                        cx.notify();
                    }),
                    cx,
                ))
            })
            // 1. Compute Backends & Hardware Acceleration
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Compute Backends & Hardware Acceleration",
                        "Manage installed llama.cpp execution runtimes, switch active accelerator, or uninstall backends.",
                        LucideIcon::Cpu,
                        Some(
                            h_flex()
                                .flex_wrap()
                                .gap(px(8.))
                                .items_center()
                                .child(
                                    crate::ui::btn("settings-troubleshoot")
                                        .small()
                                        .label("Troubleshoot")
                                        .icon(LucideIcon::Wrench)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.run_troubleshoot_diagnostics(cx);
                                        })))
                                .child(
                                    crate::ui::btn("settings-repair-btn")
                                        .small()
                                        .label("Repair")
                                        .icon(LucideIcon::Hammer)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.repair_backend(window, cx);
                                        })),
                                )
                                .child(accent_badge(active_backend_name))
                                .into_any_element(),
                        ),
                        cx,
                    ))
                    .child(
                        v_flex().w_full().gap(px(8.)).children(
                            self.backends.iter().enumerate().map(|(idx, b)| {
                                h_flex()
                                    .w_full()
                                    .p(px(12.))
                                    .justify_between()
                                    .items_center()
                                    .gap(px(8.))
                                    .rounded(px(8.))
                                    .bg(bg_input())
                                    .border_1()
                                    .border_color(if b.active { primary() } else { border_subtle() })
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(2.))
                                            .child(
                                                h_flex()
                                                    .gap(px(8.))
                                                    .items_center()
                                                    .child(div().text_xs().font_semibold().child(b.name.clone()))
                                                    .when(b.active, |r| r.child(success_badge("Active")))
                                                    .when(b.installed && !b.active, |r| {
                                                        r.child(neutral_badge("Installed"))
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground)
                                                    .child(b.desc.clone()),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap(px(6.))
                                            .when(b.installed && !b.active, |r| {
                                                r.child(
                                                    crate::ui::btn(("activate-backend", idx))
                                                        .small()
                                                        .primary()
                                                        .label("Use Backend")
                                                        .on_click(cx.listener(move |this, _, _, cx| {
                                                            let variant = this
                                                                .backends
                                                                .get(idx)
                                                                .map(|b| b.id.clone());
                                                            if let Some(variant) = variant {
                                                                this.activate_backend_variant(&variant);
                                                            }
                                                            cx.notify();
                                                        })),
                                                )
                                            })
                                            .when(!b.installed, |r| {
                                                r.child(
                                                    crate::ui::btn(("install-backend", idx))
                                                        .small()
                                                        .label("Install")
                                                        .icon(LucideIcon::Download)
                                                        .on_click(cx.listener(move |this, _, _window, cx| {
                                                            if let Some(item) = this.backends.get(idx) {
                                                                this.app_settings.active_backend = item.id.to_string();
                                                            }
                                                            this.active_tab = crate::models::Tab::Releases;
                                                            cx.notify();
                                                        })),
                                                )
                                            }),
                                    )
                            }),
                        ),
                    ),
            )
            // 2. Models Directory & Default Model
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Models Directory & Default Model",
                        "Configure where local GGUF models are stored and scanned on disk.",
                        LucideIcon::Layers,
                        None,
                        cx,
                    ))
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(6.))
                            .child(div().text_xs().font_medium().child("Models Storage Directory"))
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap(px(8.))
                                    .child(div().flex_1().min_w_0().child(crate::ui::clean_input(&self.models_dir_input, window, cx)))
                                    .child(
                                        crate::ui::btn("browse-models-dir")
                                            .label("Browse...")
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
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child("You can point this to an external drive or any folder containing .gguf models."),
                            ),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(6.))
                            .child(div().text_xs().font_medium().child("Default Startup Model"))
                            .child(crate::ui::clean_select(&self.default_model_select, false, window, cx))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child("Model automatically pre-selected when the application opens."),
                            )
                            .when(default_missing, |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(warning())
                                        .child(format!(
                                            "\"{}\" is missing from disk. It stays as the startup default until you choose another model.",
                                            default_model_display_name(&default_model)
                                        )),
                                )
                            }),
                    ),
            )
            // 3. Application Data Directory
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Application Data Directory",
                        "Location of installed backend binaries, downloads, logs, and settings.",
                        LucideIcon::HardDrive,
                        None,
                        cx,
                    ))
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(6.))
                            .child(div().text_xs().font_medium().child("Working App Data Path"))
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap(px(8.))
                                    .child(div().flex_1().min_w_0().child(crate::ui::clean_input(&self.appdata_dir_input, window, cx)))
                                    .child(
                                        crate::ui::btn("browse-appdata-dir")
                                            .label("Browse...")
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
                            ),
                    ),
            )
    }
}
