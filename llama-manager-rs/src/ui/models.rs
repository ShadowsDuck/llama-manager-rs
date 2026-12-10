use std::path::Path;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Selectable as _, Sizable as _,
    button::{ButtonGroup, ButtonVariants as _},
    checkbox::Checkbox,
    h_flex,
    scroll::ScrollableElement as _,
    slider::Slider,
    v_flex,
};
use gpui_kit::{
    Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::models::{ExecMode, ModelsSubview, Tab};
use crate::ui::theme::{bg_input, border_subtle, primary, text_primary, warning};
use crate::ui::{
    accent_badge, clean_input, clean_select, clean_switch, status_pill, success_badge,
    surface_card, surface_header, table_container, table_header_row, table_row,
};

/// (path, filename, quant, size, modified, is_active, is_external, status)
type ModelRowData = (String, String, String, String, String, bool, bool, String);

impl LlamaManagerApp {
    pub fn render_models(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        match self.models_subview {
            ModelsSubview::Installed => self.render_models_installed(window, cx).into_any_element(),
            ModelsSubview::Discover => self.render_models_discover(window, cx).into_any_element(),
        }
    }

    fn models_subview_switch(&self, cx: &mut Context<Self>) -> ButtonGroup {
        let installed = self.models_subview == ModelsSubview::Installed;
        let weak = cx.weak_entity();
        ButtonGroup::new("models-subview")
            .small()
            .child(
                crate::ui::btn("subview-installed")
                    .label("Installed")
                    .selected(installed),
            )
            .child(
                crate::ui::btn("subview-discover")
                    .label("Discover")
                    .selected(!installed),
            )
            .on_click(move |indices, _window, cx| {
                let _ = weak.update_in(cx, |this, _, cx| {
                    if indices.contains(&0) {
                        this.models_subview = ModelsSubview::Installed;
                    } else if indices.contains(&1) {
                        this.models_subview = ModelsSubview::Discover;
                    }
                    cx.notify();
                });
            })
    }

    fn render_models_discover(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let curated_len = self.curated_models.len();
        let hf_len = self.hf_results.len();

        v_flex()
            .id("models-discover-scroll")
            .h_full()
            .flex_1()
            .min_h_0()
            .w_full()
            .min_w_0()
            .gap(px(16.))
            .overflow_y_scrollbar()
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .child(self.models_subview_switch(cx)),
            )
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
                            .child(div().flex_1().min_w_0().child(clean_input(&self.hf_repo_input, window, cx)))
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

    fn render_models_installed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let list_active = theme.list_active;
        let query = self
            .models_search
            .read(cx)
            .value()
            .to_string()
            .to_lowercase();
        let total_len = self.local_models.len();
        let filtered: Vec<ModelRowData> = self
            .local_models
            .iter()
            .filter(|m| {
                query.is_empty()
                    || m.filename.to_lowercase().contains(&query)
                    || m.quant.to_lowercase().contains(&query)
            })
            .map(|m| {
                (
                    m.path.clone(),
                    m.filename.to_string(),
                    m.quant.to_string(),
                    m.size.to_string(),
                    m.modified.to_string(),
                    m.is_active,
                    m.is_external,
                    self.model_status_label(&m.path),
                )
            })
            .collect();
        let filtered_len = filtered.len();
        let selected_path = self.selected_model_path.clone();

        h_flex()
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .gap(px(14.))
            .items_stretch()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .min_h_0()
                    .gap(px(12.))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(self.models_subview_switch(cx))
                            .child(
                                h_flex()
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
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap(px(10.))
                            .items_center()
                            .child(div().flex_1().min_w_0().child(clean_input(&self.models_search, window, cx)))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!("{filtered_len} of {total_len} models")),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap(px(8.))
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!(
                                        "Models directory: {}",
                                        self.app_settings.models_dir
                                    )),
                            )
                            .child(
                                crate::ui::btn("models-dir-settings")
                                    .small()
                                    .label("Change in Settings")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_tab = Tab::Settings;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        surface_card(cx)
                            .flex_1()
                            .min_h_0()
                            .child(
                                table_container(cx)
                                    .flex_1()
                                    .min_h_0()
                                    .child(
                                        table_header_row(cx)
                                            .child(div().flex_1().min_w_0().child("Filename"))
                                            .child(div().w(px(84.)).child("Quant"))
                                            .child(div().w(px(72.)).child("Size"))
                                            .child(div().w(px(92.)).child("Modified"))
                                            .child(div().w(px(84.)).child("Status"))
                                            .child(div().w(px(168.)).text_right().child("Action")),
                                    )
                                    .child(
                                        v_flex()
                                            .id("models-table-body")
                                            .w_full()
                                            .flex_1()
                                            .min_h_0()
                                            .overflow_y_scrollbar()
                                            .when(total_len == 0, |body| {
                                                body.child(
                                                    h_flex()
                                                        .w_full()
                                                        .py(px(24.))
                                                        .justify_center()
                                                        .text_xs()
                                                        .text_color(theme.muted_foreground)
                                                        .child(
                                                            "No models in models/ directory. Place .gguf files there, import, or use Discover.",
                                                        ),
                                                )
                                            })
                                            .when(total_len > 0 && filtered_len == 0, |body| {
                                                body.child(
                                                    h_flex()
                                                        .w_full()
                                                        .py(px(24.))
                                                        .justify_center()
                                                        .text_xs()
                                                        .text_color(theme.muted_foreground)
                                                        .child("No models match the search."),
                                                )
                                            })
                                            .children(filtered.into_iter().enumerate().map(
                                                |(idx,
                                                  (path, filename, quant, size, modified, is_active, is_external, status))| {
                                                    let is_last = idx + 1 == filtered_len;
                                                    let is_selected =
                                                        selected_path.as_deref() == Some(path.as_str());
                                                    let row_path = path.clone();
                                                    let cfg_path = path.clone();
                                                    let del_path = path.clone();
                                                    let del_name: SharedString = filename.clone().into();
                                                    let status_label: SharedString = status.clone().into();
                                                    let running = status != "Stopped";
                                                    let mut row = table_row(is_last, cx)
                                                        .id(("model-row", idx))
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(move |this, _, window, cx| {
                                                            if this.selected_model_path.as_deref()
                                                                != Some(row_path.as_str())
                                                            {
                                                                this.select_model_by_path(
                                                                    &row_path, window, cx,
                                                                );
                                                            }
                                                        }));
                                                    if is_selected {
                                                        row = row.bg(list_active);
                                                    }
                                                    row.child(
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
                                                                    .child(filename),
                                                            )
                                                            .when(is_active, |r| {
                                                                r.child(success_badge("Active"))
                                                            }),
                                                    )
                                                    .child(
                                                        h_flex()
                                                            .w(px(84.))
                                                            .items_center()
                                                            .child(accent_badge(quant)),
                                                    )
                                                    .child(
                                                        div()
                                                            .w(px(72.))
                                                            .font_family("Consolas")
                                                            .text_color(theme.muted_foreground)
                                                            .child(size),
                                                    )
                                                    .child(
                                                        div()
                                                            .w(px(92.))
                                                            .text_color(theme.muted_foreground)
                                                            .truncate()
                                                            .child(modified),
                                                    )
                                                    .child(
                                                        div()
                                                            .w(px(84.))
                                                            .text_color(if running {
                                                                theme.foreground
                                                            } else {
                                                                theme.muted_foreground
                                                            })
                                                            .child(status_label),
                                                    )
                                                    .child(
                                                        h_flex()
                                                            .w(px(168.))
                                                            .justify_end()
                                                            .gap(px(6.))
                                                            .child(
                                                                crate::ui::btn(("cfg-model", idx))
                                                                    .small()
                                                                    .when(is_selected, |b| b.primary())
                                                                    .label("Configure")
                                                                    .icon(LucideIcon::SlidersHorizontal)
                                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                                        if this.selected_model_path.as_deref()
                                                                            != Some(cfg_path.as_str())
                                                                        {
                                                                            this.open_model_settings(
                                                                                &cfg_path, window, cx,
                                                                            );
                                                                        }
                                                                    })),
                                                            )
                                                            .child(
                                                                crate::ui::btn(("del-model", idx))
                                                                    .small()
                                                                    .danger()
                                                                    .icon(LucideIcon::Trash)
                                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                                        this.confirm_delete_model(
                                                                            &del_path,
                                                                            &del_name,
                                                                            is_external,
                                                                            window,
                                                                            cx,
                                                                        );
                                                                    })),
                                                            ),
                                                    )
                                                },
                                            )),
                                    ),
                            ),
                    ),
            )
            .child(self.render_model_panel(window, cx))
    }

    fn render_model_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let muted = theme.muted_foreground;

        let flash_sw = clean_switch(
            "panel-flash-attn-sw",
            self.flash_attention,
            cx.listener(|this, checked, _, cx| {
                this.flash_attention = *checked;
                cx.notify();
            }),
            window,
            cx,
        );
        let router_sw = clean_switch(
            "panel-router-mode-sw",
            self.router_mode,
            cx.listener(|this, checked, _, cx| {
                this.router_mode = *checked;
                cx.notify();
            }),
            window,
            cx,
        );

        let panel = v_flex()
            .w(px(380.))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .border_l_1()
            .border_color(border_subtle())
            .pl(px(14.))
            .gap(px(12.))
            .pt(px(2.));

        let Some(model) = self.selected_model().cloned() else {
            return panel
                .child(
                    v_flex()
                        .flex_1()
                        .min_h_0()
                        .gap(px(6.))
                        .justify_center()
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .child("Select a model to configure."),
                        )
                        .child(
                            div().text_xs().text_color(muted).child(
                                "Saved per-model settings open here when a row is selected.",
                            ),
                        ),
                )
                .into_any_element();
        };

        let dirty = self.is_config_dirty(cx);
        let status = self.model_status_label(&model.path);
        let is_running = self.instances.iter().any(|i| i.model_path == model.path);
        let lan_host =
            crate::backend::server_mgr::is_lan_bind_host(&self.host_input.read(cx).value());
        let same_filename = {
            let file_name = Path::new(&model.path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string());
            match file_name {
                Some(name) => {
                    self.local_models
                        .iter()
                        .filter(|m| {
                            Path::new(&m.path)
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                == Some(name.clone())
                        })
                        .count()
                        > 1
                }
                None => false,
            }
        };
        let ctx_presets: [(&str, &str); 7] = [
            ("2K", "2048"),
            ("4K", "4096"),
            ("8K", "8192"),
            ("16K", "16384"),
            ("32K", "32768"),
            ("64K", "65536"),
            ("128K", "131072"),
        ];
        let max_pred_presets: [(&str, &str); 6] = [
            ("Unlimited", "-1"),
            ("512", "512"),
            ("1K", "1024"),
            ("2K", "2048"),
            ("4K", "4096"),
            ("8K", "8192"),
        ];
        let ngl_presets: [(&str, u32); 5] = [
            ("CPU 0", 0),
            ("25%", 25),
            ("50%", 50),
            ("75%", 75),
            ("GPU Max", 99),
        ];
        let current_ctx = self.context_input.read(cx).value().clone();
        let current_max_pred = self.max_predict_input.read(cx).value().clone();
        let lora_adapters = self
            .loaded_config_snapshot
            .as_ref()
            .map(|cfg| cfg.lora_adapters.clone())
            .unwrap_or_default();

        panel
            .child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap(px(3.))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(div().text_sm().font_semibold().child("Model settings"))
                            .child(status_pill(status.clone(), is_running)),
                    )
                    .child(div().text_sm().font_medium().truncate().child(model.filename.clone()))
                    .child(
                        div()
                            .text_xs()
                            .font_family("Consolas")
                            .text_color(muted)
                            .truncate()
                            .child(model.path.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("{} · {}", model.quant, model.size)),
                    )
                    .when(same_filename, |head| {
                        head.child(
                            div()
                                .text_xs()
                                .text_color(warning())
                                .child(
                                    "Another model with this filename shares the same saved config.",
                                ),
                        )
                    })
                    .child(
                        h_flex()
                            .w_full()
                            .mt(px(4.))
                            .child(
                                crate::ui::btn("panel-autodetect")
                                    .small()
                                    .label("Auto-detect from GGUF")
                                    .icon(LucideIcon::Sparkles)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.auto_detect_active_gguf(window, cx);
                                    })),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .id("model-panel-scroll")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .gap(px(16.))
                    .pr(px(4.))
                    .overflow_y_scrollbar()
                    // Memory
                    .child(panel_section(
                        "Memory",
                        v_flex()
                            .w_full()
                            .min_w_0()
                            .gap(px(10.))
                            .child(
                                v_flex()
                                    .w_full()
                                    .min_w_0()
                                    .gap(px(6.))
                                    .child(div().text_xs().font_medium().child("Context Size (-c)"))
                                    .child(clean_input(&self.context_input, window, cx))
                                    .child(
                                        h_flex().flex_wrap().gap(px(4.)).children(
                                            ctx_presets.into_iter().enumerate().map(|(i, (label, val))| {
                                                let active = current_ctx == val;
                                                preset_pill(("panel-ctx-pill", i), label, active, cx)
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        this.context_input.update(cx, |s, cx| {
                                                            s.set_value(val, window, cx);
                                                        });
                                                        cx.notify();
                                                    }))
                                            }),
                                        ),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .w_full()
                                    .min_w_0()
                                    .gap(px(6.))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .justify_between()
                                            .child(div().text_xs().font_medium().child("Max Tokens (-n)"))
                                            .child(div().text_xs().text_color(muted).child("-1 = Unlimited")),
                                    )
                                    .child(clean_input(&self.max_predict_input, window, cx))
                                    .child(
                                        h_flex().flex_wrap().gap(px(4.)).children(
                                            max_pred_presets.into_iter().enumerate().map(|(i, (label, val))| {
                                                let active = current_max_pred == val;
                                                preset_pill(("panel-maxpill", i), label, active, cx)
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        this.max_predict_input.update(cx, |s, cx| {
                                                            s.set_value(val, window, cx);
                                                        });
                                                        cx.notify();
                                                    }))
                                            }),
                                        ),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .w_full()
                                    .min_w_0()
                                    .gap(px(8.))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .justify_between()
                                            .items_center()
                                            .child(div().text_xs().font_medium().child("Execution Mode & Acceleration"))
                                            .child(accent_badge(self.exec_mode.label())),
                                    )
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .min_w_0()
                                            .items_stretch()
                                            .gap(px(8.))
                                            .child(exec_mode_card(
                                                "panel-mode-gpu",
                                                "Only GPU",
                                                "Offload all layers to GPU VRAM for maximum speed",
                                                LucideIcon::Zap,
                                                self.exec_mode == ExecMode::GpuOnly,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.exec_mode = ExecMode::GpuOnly;
                                                this.gpu_layers = 99;
                                                this.ngl_slider.update(cx, |s, cx| s.set_value(99.0, window, cx));
                                                cx.notify();
                                            })))
                                            .child(exec_mode_card(
                                                "panel-mode-cpu",
                                                "Only CPU",
                                                "100% host CPU threads, zero GPU VRAM (--device none)",
                                                LucideIcon::Cpu,
                                                self.exec_mode == ExecMode::CpuOnly,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.exec_mode = ExecMode::CpuOnly;
                                                this.gpu_layers = 0;
                                                this.ngl_slider.update(cx, |s, cx| s.set_value(0.0, window, cx));
                                                cx.notify();
                                            })))
                                            .child(exec_mode_card(
                                                "panel-mode-custom",
                                                "Custom / Hybrid",
                                                "Split layers between GPU VRAM and CPU RAM",
                                                LucideIcon::SlidersHorizontal,
                                                self.exec_mode == ExecMode::Custom,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.exec_mode = ExecMode::Custom;
                                                cx.notify();
                                            }))),
                                    )
                                    .child(
                                        v_flex()
                                            .w_full()
                                            .gap(px(8.))
                                            .child(
                                                h_flex()
                                                    .w_full()
                                                    .justify_between()
                                                    .items_center()
                                                    .child(div().text_xs().font_medium().child("GPU Offload Layers (-ngl)"))
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_family("Consolas")
                                                            .font_semibold()
                                                            .text_color(text_primary())
                                                            .child(if self.gpu_layers >= 99 {
                                                                "99 (All Layers)".to_string()
                                                            } else {
                                                                self.gpu_layers.to_string()
                                                            }),
                                                    ),
                                            )
                                            .child(Slider::new(&self.ngl_slider))
                                            .child(
                                                h_flex()
                                                    .flex_wrap()
                                                    .gap(px(6.))
                                                    .children(ngl_presets.into_iter().enumerate().map(|(i, (label, layers))| {
                                                        let active = self.gpu_layers == layers;
                                                        preset_pill(("panel-ngl-pill", i), label, active, cx).on_click(
                                                            cx.listener(move |this, _, window, cx| {
                                                                this.gpu_layers = layers;
                                                                this.exec_mode = if layers == 0 {
                                                                    ExecMode::CpuOnly
                                                                } else if layers >= 99 {
                                                                    ExecMode::GpuOnly
                                                                } else {
                                                                    ExecMode::Custom
                                                                };
                                                                this.ngl_slider.update(cx, |s, cx| {
                                                                    s.set_value(layers as f32, window, cx);
                                                                });
                                                                cx.notify();
                                                            }),
                                                        )
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap(px(8.))
                                    .child(labeled_select("Cache Type K", &self.cache_k_select, window, cx))
                                    .child(labeled_select("Cache Type V", &self.cache_v_select, window, cx)),
                            )
                            .child(
                                v_flex()
                                    .w_full()
                                    .min_w_0()
                                    .gap(px(4.))
                                    .child(
                                        Checkbox::new("panel-mlock")
                                            .label("Lock Memory in RAM (--mlock)")
                                            .checked(self.mlock)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.mlock = *checked;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Checkbox::new("panel-no-mmap")
                                            .label("Disable Memory Mapping (--no-mmap)")
                                            .checked(self.no_mmap)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.no_mmap = *checked;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .w_full()
                                    .min_w_0()
                                    .gap(px(6.))
                                    .child(div().text_xs().font_medium().child("Vision Projector (--mmproj)"))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap(px(6.))
                                            .items_center()
                                            .child(div().flex_1().min_w_0().child(clean_input(&self.mmproj_input, window, cx)))
                                            .child(
                                                crate::ui::btn("panel-browse-mmproj")
                                                    .small()
                                                    .label("Link...")
                                                    .icon(LucideIcon::FolderInput)
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        let target = this.mmproj_input.clone();
                                                        this.link_file_dialog(
                                                            "Select Vision Projector (mmproj)",
                                                            target,
                                                            window,
                                                            cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                crate::ui::btn("panel-clear-mmproj")
                                                    .small()
                                                    .label("Clear")
                                                    .icon(LucideIcon::X)
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.mmproj_input.update(cx, |inp, cx| {
                                                            inp.set_value("", window, cx);
                                                        });
                                                        cx.notify();
                                                    })),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Auto-detected from the model's folder. Clear, then Save to keep it empty for this model."),
                                    ),
                            ),
                        cx,
                    ),
                )
                // Speed
                .child(panel_section(
                    "Speed",
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(10.))
                        .child(
                            v_flex()
                                .w_full()
                                .gap(px(6.))
                                .child(
                                    h_flex()
                                        .w_full()
                                        .justify_between()
                                        .items_center()
                                        .child(div().text_xs().font_medium().child("CPU Threads (-t)"))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_family("Consolas")
                                                .font_semibold()
                                                .text_color(text_primary())
                                                .child(self.cpu_threads.to_string()),
                                        ),
                                )
                                .child(Slider::new(&self.threads_slider)),
                        )
                        .child(toggle_row_card(
                            "Flash Attention (-fa)",
                            "Reduces VRAM consumption and increases prompt processing speed on supported GPUs",
                            flash_sw,
                            cx,
                        ))
                        .child(
                            h_flex()
                                .w_full()
                                .gap(px(8.))
                                .child(labeled_input("Batch Size (-b)", &self.batch_input, window, cx))
                                .child(labeled_input("Micro-batch (-ub)", &self.micro_batch_input, window, cx)),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .gap(px(8.))
                                .items_end()
                                .child(labeled_input("Parallel Slots (-np)", &self.parallel_slots_input, window, cx))
                                .child(
                                    div().flex_1().min_w_0().pb(px(6.)).child(
                                        Checkbox::new("panel-cont-batching")
                                            .label("Continuous Batching (-cb)")
                                            .checked(self.cont_batching)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.cont_batching = *checked;
                                                cx.notify();
                                            })),
                                    ),
                                ),
                        ),
                    cx,
                ))
                // Server
                .child(panel_section(
                    "Server",
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(10.))
                        .child(
                            h_flex()
                                .w_full()
                                .min_w_0()
                                .gap(px(8.))
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(6.))
                                        .child(div().text_xs().font_medium().child("Host Binding"))
                                        .child(clean_input(&self.host_input, window, cx))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted)
                                                .child("Use 127.0.0.1 for local isolation, or 0.0.0.0 to allow LAN requests."),
                                        )
                                        .when(lan_host, |host| {
                                            host.child(
                                                div()
                                                    .text_xs()
                                                    .text_color(warning())
                                                    .child("LAN bind: starting will ask you to confirm."),
                                            )
                                        }),
                                )
                                .child(
                                    v_flex()
                                        .w(px(110.))
                                        .gap(px(6.))
                                        .child(div().text_xs().font_medium().child("Port"))
                                        .child(clean_input(&self.port_input, window, cx))
                                        .child(div().text_xs().text_color(muted).child("Default: 8080")),
                                ),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .min_w_0()
                                .gap(px(4.))
                                .child(
                                    Checkbox::new("panel-metrics")
                                        .label("Prometheus Metrics (--metrics) · required for live Overview stats")
                                        .checked(true)
                                        .disabled(true),
                                )
                                .child(
                                    Checkbox::new("panel-embedding")
                                        .label("Enable Embeddings Endpoint (--embedding)")
                                        .checked(self.enable_embedding)
                                        .on_click(cx.listener(|this, checked, _, cx| {
                                            this.enable_embedding = *checked;
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .gap(px(8.))
                                .child(labeled_input("HTTP Threads", &self.threads_http_input, window, cx))
                                .child(labeled_input("Batch Threads (-tb)", &self.threads_batch_input, window, cx)),
                        )
                        .child(toggle_row_card(
                            "Router Mode (--models-path)",
                            "Dynamically serves all models in your models directory without server reboots.",
                            router_sw,
                            cx,
                        ))
                        .when(self.router_mode, |server| {
                            server.child(
                                h_flex()
                                    .w_full()
                                    .min_w_0()
                                    .gap(px(8.))
                                    .items_center()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .font_family("Consolas")
                                            .text_xs()
                                            .text_color(muted)
                                            .child(self.app_settings.models_dir.clone()),
                                    )
                                    .child(
                                        crate::ui::btn("panel-models-dir-settings")
                                            .small()
                                            .label("Change in Settings")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.active_tab = Tab::Settings;
                                                cx.notify();
                                            })),
                                    ),
                            )
                        }),
                    cx,
                ))
                // Advanced disclosure
                .child(
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .rounded(px(8.))
                        .bg(bg_input())
                        .border_1()
                        .border_color(border_subtle())
                        .child(
                            h_flex()
                                .id("panel-adv-toggle")
                                .w_full()
                                .px(px(12.))
                                .py(px(10.))
                                .justify_between()
                                .items_center()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.config_adv_open = !this.config_adv_open;
                                    cx.notify();
                                }))
                                .child(
                                    h_flex()
                                        .gap(px(8.))
                                        .items_center()
                                        .child(
                                            gpui_kit::component::Icon::new(if self.config_adv_open {
                                                LucideIcon::ChevronDown
                                            } else {
                                                LucideIcon::ChevronRight
                                            })
                                            .small(),
                                        )
                                        .child(div().text_xs().font_semibold().child("Advanced")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("Sampling, Thinking, RoPE, Speculative, Adapters"),
                                ),
                        )
                        .when(self.config_adv_open, |acc| {
                            acc.child(
                                v_flex()
                                    .w_full()
                                    .min_w_0()
                                    .p(px(12.))
                                    .gap(px(14.))
                                    .border_t_1()
                                    .border_color(border_subtle())
                                    .child(panel_section(
                                        "Sampling",
                                        v_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap(px(8.))
                                            .child(
                                                h_flex()
                                                    .w_full()
                                                    .gap(px(8.))
                                                    .child(labeled_input("Temperature (--temp)", &self.temp_input, window, cx))
                                                    .child(labeled_input("Top-P (--top-p)", &self.top_p_input, window, cx))
                                                    .child(labeled_input("Top-K (--top-k)", &self.top_k_input, window, cx)),
                                            )
                                            .child(
                                                h_flex()
                                                    .w_full()
                                                    .gap(px(8.))
                                                    .child(labeled_input("Min-P (--min-p)", &self.min_p_input, window, cx))
                                                    .child(labeled_input("Typical P (--typical)", &self.typical_input, window, cx))
                                                    .child(labeled_input("Repeat Penalty", &self.repeat_penalty_input, window, cx)),
                                            )
                                            .child(
                                                h_flex()
                                                    .w_full()
                                                    .gap(px(8.))
                                                    .child(labeled_input("Repeat Last N", &self.repeat_last_n_input, window, cx))
                                                    .child(labeled_input("Presence Penalty", &self.presence_penalty_input, window, cx))
                                                    .child(labeled_input("Frequency Penalty", &self.frequency_penalty_input, window, cx)),
                                            )
                                            .child(labeled_input("Seed (--seed)", &self.seed_input, window, cx)),
                                        cx,
                                    ))
                                    .child(panel_section(
                                        "Thinking",
                                        v_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap(px(8.))
                                            .child(labeled_select(
                                                "Reasoning Format (--reasoning-format)",
                                                &self.reasoning_format_select,
                                                window,
                                                cx,
                                            ))
                                            .child(labeled_select(
                                                "Default Effort (--reasoning-effort)",
                                                &self.reasoning_effort_select,
                                                window,
                                                cx,
                                            ))
                                            .child(
                                                Checkbox::new("panel-jinja")
                                                    .label("Jinja Template Engine (--jinja)")
                                                    .checked(self.enable_jinja)
                                                    .on_click(cx.listener(|this, checked, _, cx| {
                                                        this.enable_jinja = *checked;
                                                        cx.notify();
                                                    })),
                                            ),
                                        cx,
                                    ))
                                    .child(panel_section(
                                        "Context extension & Multi-GPU",
                                        v_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap(px(8.))
                                            .child(
                                                h_flex()
                                                    .w_full()
                                                    .gap(px(8.))
                                                    .child(labeled_select("RoPE Scaling Mode", &self.rope_scaling_select, window, cx))
                                                    .child(labeled_input("RoPE Scale Factor", &self.rope_scale_input, window, cx)),
                                            )
                                            .child(
                                                h_flex()
                                                    .w_full()
                                                    .gap(px(8.))
                                                    .child(labeled_input("RoPE Base Frequency", &self.rope_freq_base_input, window, cx))
                                                    .child(labeled_input("Main GPU Index", &self.main_gpu_input, window, cx)),
                                            )
                                            .child(labeled_select("Multi-GPU Split Mode", &self.split_mode_select, window, cx)),
                                        cx,
                                    ))
                                    .child(panel_section(
                                        "Speculative decoding",
                                        v_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap(px(6.))
                                            .child(div().text_xs().font_medium().child("Draft Model (-md)"))
                                            .child(
                                                h_flex()
                                                    .w_full()
                                                    .min_w_0()
                                                    .gap(px(6.))
                                                    .items_center()
                                                    .child(div().flex_1().min_w_0().child(clean_input(&self.draft_model_input, window, cx)))
                                                    .child(
                                                        crate::ui::btn("panel-browse-draft")
                                                            .small()
                                                            .label("Link...")
                                                            .icon(LucideIcon::FolderInput)
                                                            .on_click(cx.listener(|this, _, window, cx| {
                                                                let target = this.draft_model_input.clone();
                                                                this.link_file_dialog(
                                                                    "Select Draft Model (GGUF)",
                                                                    target,
                                                                    window,
                                                                    cx,
                                                                );
                                                            })),
                                                    )
                                                    .child(
                                                        crate::ui::btn("panel-clear-draft")
                                                            .small()
                                                            .label("Clear")
                                                            .icon(LucideIcon::X)
                                                            .on_click(cx.listener(|this, _, window, cx| {
                                                                this.draft_model_input.update(cx, |inp, cx| {
                                                                    inp.set_value("", window, cx);
                                                                });
                                                                cx.notify();
                                                            })),
                                                    ),
                                            ),
                                        cx,
                                    ))
                                    .child(panel_section(
                                        "Adapters",
                                        v_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap(px(4.))
                                            .when(lora_adapters.is_empty(), |list| {
                                                list.child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(muted)
                                                        .child("No LoRA adapters linked."),
                                                )
                                            })
                                            .children(lora_adapters.iter().map(|adapter| {
                                                div()
                                                    .w_full()
                                                    .min_w_0()
                                                    .truncate()
                                                    .font_family("Consolas")
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(format!(
                                                        "{} · scale {:.2} · {}",
                                                        adapter.path,
                                                        adapter.scale,
                                                        if adapter.enabled { "enabled" } else { "disabled" }
                                                    ))
                                            }))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child("Saved adapters are preserved when you save."),
                                            ),
                                        cx,
                                    ))
                                    .child(panel_section(
                                        "Extra arguments",
                                        v_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap(px(6.))
                                            .child(clean_input(&self.extra_args_input, window, cx))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child("Passed through to llama-server as-is."),
                                            ),
                                        cx,
                                    )),
                            )
                        }),
                )
                // Profiles placeholder (approved disabled card, no behavior)
                .child(
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .p(px(12.))
                        .gap(px(6.))
                        .rounded(px(8.))
                        .bg(bg_input())
                        .border_1()
                        .border_color(border_subtle())
                        .child(div().text_xs().font_semibold().child("Profiles"))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(
                                    "Not available yet. One model will be able to keep several named configurations.",
                                ),
                        )
                        .child(
                            h_flex().w_full().child(
                                crate::ui::btn("panel-profile-save")
                                    .small()
                                    .label("Save as new profile")
                                    .disabled(true),
                            ),
                        ),
                ),
            )
            .child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .border_t_1()
                    .border_color(border_subtle())
                    .pt(px(10.))
                    .gap(px(8.))
                    .flex_shrink_0()
                    .child(
                        div()
                            .text_xs()
                            .when(dirty, |d| d.font_semibold())
                            .text_color(if dirty { theme.foreground } else { muted })
                            .child(if dirty { "Unsaved changes" } else { "All changes saved" }),
                    )
                    .when(is_running, |foot| {
                        foot.child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Changes apply on next start."),
                        )
                    })
                    .child(
                        h_flex()
                            .w_full()
                            .gap(px(8.))
                            .child(
                                crate::ui::btn("panel-reset")
                                    .small()
                                    .label("Reset")
                                    .icon(LucideIcon::RotateCcw)
                                    .disabled(!dirty)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reset_model_settings(window, cx);
                                    })),
                            )
                            .child(
                                crate::ui::btn("panel-save")
                                    .small()
                                    .primary()
                                    .label("Save")
                                    .icon(LucideIcon::CircleCheck)
                                    .disabled(!dirty)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_current_model_config(cx);
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}

fn panel_section(
    title: &'static str,
    content: impl IntoElement,
    cx: &gpui_kit::App,
) -> gpui_kit::Div {
    let theme = cx.theme().clone();
    v_flex()
        .w_full()
        .min_w_0()
        .gap(px(8.))
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(theme.muted_foreground)
                .child(title),
        )
        .child(content)
}

fn preset_pill(
    id: (&'static str, usize),
    label: &'static str,
    active: bool,
    cx: &gpui_kit::App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let sky = primary();
    let theme = cx.theme().clone();
    div()
        .id(id)
        .px(px(10.))
        .py(px(4.))
        .rounded(px(6.))
        .cursor_pointer()
        .text_xs()
        .font_medium()
        .border_1()
        .border_color(if active { sky } else { border_subtle() })
        .bg(if active {
            sky.opacity(0.16)
        } else {
            bg_input()
        })
        .text_color(if active { sky } else { theme.muted_foreground })
        .child(label)
}

fn exec_mode_card(
    id: &'static str,
    title: &'static str,
    desc: &'static str,
    icon: LucideIcon,
    active: bool,
    cx: &gpui_kit::App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let theme = cx.theme().clone();
    let sky = primary();
    v_flex()
        .id(id)
        .flex_1()
        .w_0()
        .min_w_0()
        .min_h(px(96.))
        .p(px(10.))
        .gap(px(4.))
        .rounded(px(8.))
        .cursor_pointer()
        .border_1()
        .border_color(if active { sky } else { border_subtle() })
        .bg(if active {
            sky.opacity(0.10)
        } else {
            bg_input()
        })
        .child(
            h_flex()
                .gap(px(6.))
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(if active { sky } else { theme.muted_foreground })
                        .child(title),
                )
                .child(
                    gpui_kit::component::Icon::new(icon)
                        .xsmall()
                        .text_color(if active { sky } else { theme.muted_foreground }),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(desc),
        )
}

fn toggle_row_card(
    title: &'static str,
    desc: &'static str,
    control: impl IntoElement,
    cx: &gpui_kit::App,
) -> gpui_kit::Div {
    let theme = cx.theme().clone();
    h_flex()
        .w_full()
        .min_w_0()
        .p(px(12.))
        .justify_between()
        .items_center()
        .gap(px(12.))
        .rounded(px(8.))
        .bg(bg_input())
        .border_1()
        .border_color(border_subtle())
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(div().text_xs().font_semibold().child(title))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(desc),
                ),
        )
        .child(control)
}

fn labeled_input(
    label: impl Into<SharedString>,
    state: &Entity<gpui_kit::component::input::InputState>,
    window: &Window,
    cx: &gpui_kit::App,
) -> gpui_kit::Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(4.))
        .child(div().text_xs().child(label.into()))
        .child(clean_input(state, window, cx))
}

fn labeled_select(
    label: impl Into<SharedString>,
    state: &Entity<
        gpui_kit::component::select::SelectState<
            gpui_kit::component::select::SearchableVec<SharedString>,
        >,
    >,
    window: &Window,
    cx: &gpui_kit::App,
) -> gpui_kit::Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(4.))
        .child(div().text_xs().child(label.into()))
        .child(clean_select(state, true, window, cx))
}
