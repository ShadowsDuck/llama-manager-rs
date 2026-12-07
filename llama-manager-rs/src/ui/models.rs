use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme, Sizable as _,
    button::ButtonVariants as _,
    h_flex,
    v_flex,
};
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::models::Tab;
use crate::ui::{
    accent_badge, success_badge, surface_card, surface_header, table_container, table_header_row,
    table_row,
};

impl LlamaManagerApp {
    pub fn render_models(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let local_len = self.local_models.len();
        let curated_len = self.curated_models.len();
        let hf_len = self.hf_results.len();

        v_flex()
            .w_full()
            .min_w_0()
            .gap(px(16.))
            // 1. Installed Models
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Installed Models",
                        "Local .gguf files discovered in the models directory.",
                        LucideIcon::Layers,
                        Some(
                            h_flex()
                                .flex_wrap()
                                .gap(px(8.))
                                .child(
                                    crate::ui::btn("import-gguf-models")
                                        .small()
                                        .label("Import GGUF...")
                                        .icon(LucideIcon::FolderInput)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.import_gguf_async(window, cx);
                                        })),
                                )
                                .child(
                                    crate::ui::btn("refresh-models")
                                        .small()
                                        .label("Refresh")
                                        .icon(LucideIcon::RefreshCw)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.refresh_models_from_disk(cx);
                                            this.sync_select_models(window, cx);
                                            cx.notify();
                                        })),
                                )
                                .into_any_element(),
                        ),
                        cx,
                    ))
                    .child(
                        table_container(cx)
                            .child(
                                table_header_row(cx)
                                    .child(div().flex_1().min_w_0().child("Filename"))
                                    .child(div().w(px(84.)).child("Quant"))
                                    .child(div().w(px(72.)).child("Size"))
                                    .child(div().w(px(116.)).child("Modified"))
                                    .child(div().w(px(156.)).text_right().child("Action")),
                            )
                            .when(self.local_models.is_empty(), |tbl| {
                                tbl.child(
                                    h_flex()
                                        .w_full()
                                        .py(px(24.))
                                        .justify_center()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("No models in models/ directory. Place .gguf files there or download below."),
                                )
                            })
                            .children(self.local_models.iter().enumerate().map(|(idx, m)| {
                                let is_last = idx + 1 == local_len;
                                let is_active = m.is_active;
                                table_row(is_last, cx)
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(8.))
                                            .items_center()
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .truncate()
                                                    .font_medium()
                                                    .child(m.filename.clone()),
                                            )
                                            .when(is_active, |row| row.child(success_badge("Active"))),
                                    )
                                    .child(
                                        h_flex()
                                            .w(px(84.))
                                            .items_center()
                                            .child(accent_badge(m.quant.clone())),
                                    )
                                    .child(
                                        div()
                                            .w(px(72.))
                                            .font_family("Consolas")
                                            .text_color(theme.muted_foreground)
                                            .child(m.size.clone()),
                                    )
                                    .child(
                                        div()
                                            .w(px(116.))
                                            .text_color(theme.muted_foreground)
                                            .truncate()
                                            .child(m.modified.clone()),
                                    )
                                    .child(
                                        h_flex()
                                            .w(px(156.))
                                            .justify_end()
                                            .gap(px(6.))
                                            .child(
                                                crate::ui::btn(("use-model", idx))
                                                    .small()
                                                    .when(is_active, |b| b.primary().label("Active"))
                                                    .when(!is_active, |b| b.label("Select"))
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        this.select_model_by_index(idx, window, cx);
                                                    })),
                                            )
                                            .child(
                                                crate::ui::btn(("cfg-model", idx))
                                                    .small()
                                                    .icon(LucideIcon::SlidersHorizontal)
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        this.select_model_by_index(idx, window, cx);
                                                        this.active_tab = Tab::Configuration;
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                crate::ui::btn(("del-model", idx))
                                                    .small()
                                                    .danger()
                                                    .icon(LucideIcon::Trash)
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        if !this.instances.is_empty() {
                                                            this.push_toast(
                                                                crate::models::ToastKind::Warning,
                                                                "Server Running",
                                                                "Please stop the running server before deleting or unlinking models.",
                                                                cx,
                                                            );
                                                            cx.notify();
                                                            return;
                                                        }
                                                        if let Some(m) = this.local_models.get(idx).cloned() {
                                                            let _ = crate::backend::models_mgr::delete_model(
                                                                &this.app_data_dir,
                                                                std::path::Path::new(&m.path),
                                                                m.is_external,
                                                            );
                                                            this.push_toast(
                                                                crate::models::ToastKind::Info,
                                                                "Model Removed",
                                                                format!("Removed {}", m.filename),
                                                                cx,
                                                            );
                                                            this.refresh_models_from_disk(cx);
                                                            this.sync_select_models(window, cx);
                                                            cx.notify();
                                                        }
                                                    })),
                                            ),
                                    )
                            })),
                    ),
            )
            // 2. Curated Models
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Curated Models (1-Click Download)",
                        "Pre-tested, high-quality models optimized for 8GB-12GB VRAM cards like RTX 3060.",
                        LucideIcon::CloudDownload,
                        None,
                        cx,
                    ))
                    .child(
                        table_container(cx)
                            .child(
                                table_header_row(cx)
                                    .child(div().w(px(180.)).child("Model"))
                                    .child(div().flex_1().min_w_0().child("Task / Profile"))
                                    .child(div().w(px(84.)).child("Quant"))
                                    .child(div().w(px(72.)).child("Size"))
                                    .child(div().w(px(84.)).text_right().child("Download")),
                            )
                            .children(self.curated_models.iter().enumerate().map(|(idx, m)| {
                                let is_last = idx + 1 == curated_len;
                                let fname = m.filename.clone();
                                table_row(is_last, cx)
                                    .child(
                                        div()
                                            .w(px(180.))
                                            .truncate()
                                            .font_medium()
                                            .child(m.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_color(theme.muted_foreground)
                                            .child(m.profile.clone()),
                                    )
                                    .child(
                                        h_flex()
                                            .w(px(84.))
                                            .items_center()
                                            .child(accent_badge(m.quant.clone())),
                                    )
                                    .child(
                                        div()
                                            .w(px(72.))
                                            .font_family("Consolas")
                                            .child(m.size.clone()),
                                    )
                                    .child(
                                        h_flex().w(px(84.)).justify_end().child({
                                            let dl_url = m.download_url.to_string();
                                            let dl_name = fname.to_string();
                                            let row_busy = self
                                                .active_download
                                                .as_ref()
                                                .is_some_and(|d| d.filename == dl_name);
                                            crate::ui::btn_disableable(("get-curated", idx), row_busy)
                                                .small()
                                                .label("Get")
                                                .icon(LucideIcon::Download)
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.download_model_async(
                                                        dl_url.clone(),
                                                        dl_name.clone(),
                                                        window,
                                                        cx,
                                                    );
                                                }))
                                        }),
                                    )
                            })),
                    ),
            )
            // 3. Hugging Face GGUF Downloader
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Hugging Face GGUF Downloader",
                        "Download any community GGUF repository directly.",
                        LucideIcon::Search,
                        None,
                        cx,
                    ))
                    .child(
                        h_flex()
                            .w_full()
                            .gap(px(8.))
                            .child(div().flex_1().min_w_0().child(crate::ui::clean_input(&self.hf_repo_input, window, cx)))
                            .child(
                                crate::ui::btn("hf-inspect-btn")
                                    .label(if self.hf_loading { "Loading..." } else { "Inspect Repo" })
                                    .icon(LucideIcon::Search)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.fetch_hf_repo_async(cx);
                                    })),
                            ),
                    )
                    .when(!self.hf_results.is_empty(), |card| {
                        card.child(
                            table_container(cx)
                                .child(
                                    table_header_row(cx)
                                        .child(div().flex_1().min_w_0().child("GGUF File"))
                                        .child(div().w(px(84.)).child("Quant"))
                                        .child(div().w(px(80.)).child("Size"))
                                        .child(div().w(px(84.)).text_right().child("Download")),
                                )
                                .children(self.hf_results.iter().enumerate().map(|(idx, f)| {
                                    table_row(idx + 1 == hf_len, cx)
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .font_medium()
                                                .child(f.filename.clone()),
                                        )
                                        .child(
                                            h_flex()
                                                .w(px(84.))
                                                .items_center()
                                                .child(accent_badge(f.quant.clone())),
                                        )
                                        .child(
                                            div()
                                                .w(px(80.))
                                                .font_family("Consolas")
                                                .child(f.size.clone()),
                                        )
                                        .child(
                                            h_flex().w(px(84.)).justify_end().child({
                                                let url = f.download_url.clone();
                                                let name = f.filename.to_string();
                                                let row_busy = self
                                                    .active_download
                                                    .as_ref()
                                                    .is_some_and(|d| d.filename == name);
                                                crate::ui::btn_disableable(("hf-dl", idx), row_busy)
                                                    .small()
                                                    .label("Get")
                                                    .icon(LucideIcon::Download)
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        this.download_model_async(
                                                            url.clone(),
                                                            name.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    }))
                                            }),
                                        )
                                })),
                        )
                    }),
            )
    }
}
