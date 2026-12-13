use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::backend_actions::default_model_display_name;
use crate::ui::theme::warning;
use crate::ui::{surface_card, surface_header};

impl LlamaManagerApp {
    pub fn render_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();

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
