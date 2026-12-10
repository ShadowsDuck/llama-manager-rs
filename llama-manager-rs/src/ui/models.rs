use std::cmp::Ordering;
use std::path::Path;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Icon, Selectable as _, Sizable as _,
    button::{ButtonGroup, ButtonVariants as _},
    h_flex,
    input::Textarea,
    scroll::ScrollableElement as _,
    slider::Slider,
    table::{Column, ColumnSort, DataTable, TableDelegate, TableState},
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::{
    AnyElement, AnyView, App, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::LlamaManagerApp;
use crate::backend::log_parse::{estimate_memory, format_bytes};
use crate::models::{ExecMode, ModelsSubview, Tab, ToastKind};
use crate::ui::theme::{
    accent, bg_card, bg_input, border_input, border_subtle, primary, raised, step, text_muted,
    text_primary, text_secondary, warning,
};
use crate::ui::{
    accent_badge, clean_input, clean_select, clean_switch, status_pill, surface_card,
    surface_header, table_container, table_header_row, table_row,
};

/// Context slider ladder: powers of two from 128 to 262144. The numeric
/// input beside the slider accepts any value; the slider snaps to the
/// nearest step.
pub const CTX_STEPS: [i32; 12] = [
    128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536, 131072, 262144,
];

/// Index of the ladder step nearest to the given value (log scale).
fn ctx_step_index(value: i32) -> usize {
    let mut best = 0usize;
    let mut best_distance = f64::INFINITY;
    for (index, step) in CTX_STEPS.iter().enumerate() {
        let distance = ((value.max(1) as f64).ln() - (*step as f64).ln()).abs();
        if distance < best_distance {
            best_distance = distance;
            best = index;
        }
    }
    best
}

fn commafy(value: i32) -> String {
    let mut digits = value.unsigned_abs().to_string();
    let mut grouped = String::new();
    while digits.len() > 3 {
        let split = digits.len() - 3;
        grouped = format!(",{}{}", &digits[split..], grouped);
        digits.truncate(split);
    }
    format!("{}{}{}", if value < 0 { "-" } else { "" }, digits, grouped)
}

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
            .p(px(16.))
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
        let work = h_flex()
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .items_stretch()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .min_h_0()
                    .p(px(16.))
                    .gap(px(16.))
                    .child(self.render_models_card(window, cx))
                    .child(self.render_profiles_card(window, cx)),
            )
            .child(self.render_model_panel(window, cx));

        v_flex()
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .child(div().flex_1().min_h_0().min_w_0().child(work))
            .child(self.render_command_bar(window, cx))
    }

    /// Bottom command preview, mirroring the demo footer: the exact
    /// arguments the current panel settings would launch with.
    fn render_command_bar(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let command = if self.selected_model().is_some() {
            crate::backend::server_mgr::build_server_args(&self.collect_server_config(cx)).join(" ")
        } else {
            String::new()
        };
        let copy_text = command.clone();
        let has_command = !command.is_empty();

        h_flex()
            .w_full()
            .flex_shrink_0()
            .items_center()
            .gap(px(16.))
            .px(px(24.))
            .py(px(10.))
            .border_t_1()
            .border_color(border_subtle())
            .bg(bg_card())
            .child(
                div()
                    .w(px(72.))
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(muted)
                    .child("Command"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(if has_command { text_secondary() } else { muted })
                    .child(if has_command {
                        SharedString::from(command)
                    } else {
                        SharedString::from("Select a model to preview the launch command.")
                    }),
            )
            .child(
                crate::ui::btn_disableable("models-copy-command", !has_command)
                    .small()
                    .label("Copy")
                    .icon(LucideIcon::Copy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                            copy_text.clone(),
                        ));
                        this.push_toast(
                            ToastKind::Info,
                            "Command Copied",
                            "Launch command copied to the clipboard.",
                            cx,
                        );
                    })),
            )
    }

    /// Catalog card: one surface, a real card header, and a DataTable body.
    fn render_models_card(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let table = self.models_table.clone();
        let models_dir = self.app_settings.models_dir.clone();

        v_flex()
            .w_full()
            .min_w_0()
            .flex_1()
            .min_h_0()
            .rounded(px(12.))
            .bg(bg_card())
            .overflow_hidden()
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .px(px(16.))
                    .pt(px(16.))
                    .pb(px(8.))
                    .child(
                        v_flex()
                            .max_w(px(360.))
                            .flex_shrink_0()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .whitespace_nowrap()
                                    .child("Models"),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(muted)
                                    .child(models_dir.clone()),
                            ),
                    )
                    .child(div().flex_1().min_w_0())
                    .child(
                        crate::ui::btn("models-dir-settings")
                            .small()
                            .label("Choose folder")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.browse_models_dir_async(window, cx);
                            })),
                    )
                    .child(
                        crate::ui::btn("import-gguf-models")
                            .small()
                            .label("Add file")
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
                                this.sync_models_table(cx);
                                this.sync_models_table_selection(cx);
                                cx.notify();
                            })),
                    )
                    .child(div().w(px(200.)).flex_shrink_0().child(clean_input(
                        &self.models_search,
                        window,
                        cx,
                    ))),
            )
            .child(match table {
                Some(table) => div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(DataTable::new(&table).bordered(false).small())
                    .into_any_element(),
                None => div()
                    .flex_1()
                    .min_h_0()
                    .p(px(16.))
                    .text_xs()
                    .text_color(muted)
                    .child("Models table is not ready.")
                    .into_any_element(),
            })
    }

    /// Profiles card. Named profiles are not persisted yet, so the table shows
    /// the one profile that exists today: the saved default for this model.
    fn render_profiles_card(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let selected = self.selected_model().cloned();
        let subtitle = match &selected {
            Some(model) => model.filename.to_string(),
            None => "Select a model to see its default profile".to_string(),
        };
        self.sync_profiles_table(cx);
        let profiles_table = self.profiles_table.clone();
        let has_rows = profiles_table
            .as_ref()
            .is_some_and(|table| !table.read(cx).delegate().rows().is_empty());
        let empty_msg = if selected.is_none() {
            "Select a model to see its default profile."
        } else {
            "No profiles match the search."
        };

        let body: AnyElement = match (profiles_table, has_rows) {
            (Some(table), true) => div()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .child(DataTable::new(&table).bordered(false).small())
                .into_any_element(),
            _ => div()
                .flex_1()
                .min_h_0()
                .px(px(16.))
                .py(px(10.))
                .text_xs()
                .text_color(muted)
                .child(empty_msg)
                .into_any_element(),
        };

        v_flex()
            .w_full()
            .min_w_0()
            .flex_1()
            .min_h_0()
            .rounded(px(12.))
            .bg(bg_card())
            .overflow_hidden()
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .px(px(16.))
                    .pt(px(16.))
                    .pb(px(8.))
                    .child(
                        v_flex()
                            .max_w(px(360.))
                            .flex_shrink_0()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .whitespace_nowrap()
                                    .child("Profiles"),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(subtitle),
                            ),
                    )
                    .child(div().flex_1().min_w_0())
                    .child(div().w(px(200.)).flex_shrink_0().child(clean_input(
                        &self.profiles_search,
                        window,
                        cx,
                    ))),
            )
            .child(body)
    }

    fn render_model_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let secondary = text_secondary();
        let query = self.panel_search.read(cx).value().to_lowercase();
        let want = |keys: &str| query.is_empty() || keys.to_lowercase().contains(&query);
        let panel_weak = cx.weak_entity();

        let panel = v_flex()
            .w(px(400.))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .min_w_0()
            .bg(bg_card())
            .border_l_1()
            .border_color(border_subtle())
            .overflow_hidden();

        let Some(model) = self.selected_model().cloned() else {
            return panel
                .child(
                    v_flex()
                        .flex_1()
                        .min_h_0()
                        .p(px(18.))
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
        let max_pred_presets: [(&str, &str); 6] = [
            ("Unlimited", "-1"),
            ("512", "512"),
            ("1K", "1024"),
            ("2K", "2048"),
            ("4K", "4096"),
            ("8K", "8192"),
        ];
        let current_max_pred = self.max_predict_input.read(cx).value().to_string();
        let lora_adapters = self
            .loaded_config_snapshot
            .as_ref()
            .map(|cfg| cfg.lora_adapters.clone())
            .unwrap_or_default();

        let plan = self.launcher_plan(cx);
        let gpu = plan
            .gpu
            .or(if self.gpu_devices.len() == 1 {
                Some(0)
            } else {
                None
            })
            .and_then(|index| self.gpu_devices.get(index))
            .cloned();
        let live = self.hw_live.lock().map(|v| v.clone()).unwrap_or_default();

        let advanced_sw = clean_switch(
            "panel-advanced-sw",
            self.config_adv_open,
            {
                let weak = panel_weak.clone();
                move |checked, _, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.config_adv_open = *checked;
                        cx.notify();
                    });
                }
            },
            window,
            cx,
        );

        // Memory estimate block, mirroring the demo header.
        let mut estimate = v_flex().w_full().min_w_0().gap(px(4.)).child(
            h_flex().w_full().items_center().child(
                crate::ui::btn("panel-est-toggle")
                    .small()
                    .ghost()
                    .label("Memory estimate")
                    .icon(if self.panel_est_open {
                        LucideIcon::ChevronUp
                    } else {
                        LucideIcon::ChevronDown
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.panel_est_open = !this.panel_est_open;
                        cx.notify();
                    })),
            ),
        );
        if let Some(gpu) = &gpu {
            let capacity = gpu.total_bytes.max(1);
            let used = plan.estimate.total.unwrap_or(0);
            estimate = estimate
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .text_xs()
                        .child(
                            h_flex()
                                .min_w_0()
                                .gap(px(6.))
                                .items_center()
                                .child(div().text_color(muted).child("VRAM"))
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .text_color(muted.opacity(0.8))
                                        .child(gpu.name.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .font_family("Consolas")
                                .text_color(secondary)
                                .child(format!(
                                    "{} / {}",
                                    format_bytes(used),
                                    format_bytes(gpu.total_bytes)
                                )),
                        ),
                )
                .child(meter_segments(
                    &[
                        (plan.estimate.weights.unwrap_or(0), text_muted()),
                        (plan.estimate.kv.unwrap_or(0), accent()),
                        (plan.estimate.buffers.unwrap_or(0), step()),
                    ],
                    capacity,
                    plan.fits == Some(false),
                ))
                .when(self.panel_est_open, |estimate| {
                    estimate.child(
                        div()
                            .text_xs()
                            .font_family("Consolas")
                            .text_color(muted)
                            .child(format!(
                                "Weights {} · KV {} · Buffers {}",
                                bytes_or_dash(plan.estimate.weights),
                                bytes_or_dash(plan.estimate.kv),
                                bytes_or_dash(plan.estimate.buffers)
                            )),
                    )
                });
            if plan.fits == Some(false)
                && let Some(free) = plan.free
                && let Some(total) = plan.estimate.total
            {
                let fit_text = self
                    .fit_context(cx, Some(free))
                    .map(|fit| format!(". Fit to VRAM sets Context to {}.", commafy(fit)))
                    .unwrap_or_default();
                estimate = estimate.child(div().text_xs().text_color(warning()).child(format!(
                    "Over by {}{}",
                    format_bytes(total.saturating_sub(free)),
                    fit_text
                )));
            }
        } else {
            estimate = estimate.child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child("No GPU reported by the backend."),
            );
        }
        if let (Some(ram_used), Some(ram_total)) = (live.ram_used, live.ram_total)
            && ram_total > 0
        {
            estimate =
                estimate
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .text_xs()
                            .child(div().text_color(muted).child("RAM"))
                            .child(div().font_family("Consolas").text_color(secondary).child(
                                format!("{} / {}", format_bytes(ram_used), format_bytes(ram_total)),
                            )),
                    )
                    .child(meter(
                        (ram_used as f32 / ram_total as f32).clamp(0.0, 1.0),
                        text_muted(),
                        false,
                    ));
        }

        // ---- Settings groups ------------------------------------------------
        let mut groups: Vec<(&'static str, Vec<AnyElement>)> = Vec::new();
        let show_advanced = self.config_adv_open || !query.is_empty();

        let mut memory: Vec<AnyElement> = Vec::new();
        if want("context ctx tokens -c --ctx-size") {
            memory.push(
                v_flex()
                    .id("panel-ctx-row")
                    .group("Context")
                    .w_full()
                    .min_w_0()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(5.))
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .items_center()
                            .gap(px(4.))
                            .child(div().text_xs().text_color(secondary).child("Context"))
                            .child(
                                div()
                                    .id("panel-ctx-info")
                                    .cursor_default()
                                    .opacity(0.)
                                    .group_hover("Context", |style| style.opacity(1.))
                                    .tooltip(move |window, cx| {
                                        build_hint_tooltip(
                                            "How many tokens the model keeps in memory. Larger values use more VRAM for the KV cache. Type a number, or drag to a power-of-two step."
                                                .into(),
                                            window,
                                            cx,
                                        )
                                    })
                                    .child(
                                        Icon::new(LucideIcon::Info)
                                            .xsmall()
                                            .text_color(text_muted()),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .items_center()
                            .gap(px(16.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(Slider::new(&self.ctx_slider)),
                            )
                            .child(
                                div()
                                    .w(px(96.))
                                    .flex_shrink_0()
                                    .child(clean_input(&self.context_input, window, cx)),
                            ),
                    )
                    .into_any_element(),
            );
        }
        if want("gpu memory acceleration auto manual cpu") {
            memory.push(
                panel_row(
                    "GPU memory",
                    "Auto offloads every layer. Manual lets you pick the layer count. CPU only runs with --device none.",
                    h_flex().w(px(196.)).justify_end().child(
                        ButtonGroup::new("panel-gpu-mode")
                            .small()
                            .child(
                                crate::ui::btn("panel-gpu-auto")
                                    .label("Auto")
                                    .selected(self.exec_mode == ExecMode::GpuOnly),
                            )
                            .child(
                                crate::ui::btn("panel-gpu-manual")
                                    .label("Manual")
                                    .selected(self.exec_mode == ExecMode::Custom),
                            )
                            .child(
                                crate::ui::btn("panel-gpu-cpu")
                                    .label("CPU only")
                                    .selected(self.exec_mode == ExecMode::CpuOnly),
                            )
                            .on_click({
                                let weak = panel_weak.clone();
                                move |indices, window, cx| {
                                    let _ = weak.update(cx, |this, cx| {
                                        if indices.contains(&0) {
                                            this.exec_mode = ExecMode::GpuOnly;
                                            this.gpu_layers = 99;
                                            this.ngl_slider.update(cx, |slider, cx| {
                                                slider.set_value(99.0, window, cx);
                                            });
                                        } else if indices.contains(&1) {
                                            this.exec_mode = ExecMode::Custom;
                                        } else if indices.contains(&2) {
                                            this.exec_mode = ExecMode::CpuOnly;
                                            this.gpu_layers = 0;
                                            this.ngl_slider.update(cx, |slider, cx| {
                                                slider.set_value(0.0, window, cx);
                                            });
                                        }
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                )
                .into_any_element(),
            );
        }
        if want("gpu layers ngl offload") && self.exec_mode == ExecMode::Custom {
            memory.push(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap(px(4.))
                    .px(px(8.))
                    .py(px(5.))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(div().text_xs().text_color(secondary).child("GPU layers"))
                            .child(
                                div()
                                    .w(px(96.))
                                    .flex_shrink_0()
                                    .px(px(8.))
                                    .py(px(4.))
                                    .rounded(px(6.))
                                    .bg(bg_input())
                                    .border_1()
                                    .border_color(border_input())
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_right()
                                    .text_color(text_primary())
                                    .child(if self.gpu_layers >= 99 {
                                        "All".to_string()
                                    } else {
                                        self.gpu_layers.to_string()
                                    }),
                            ),
                    )
                    .child(Slider::new(&self.ngl_slider))
                    .into_any_element(),
            );
        }
        if want("kv cache type k v precision") {
            memory.push(
                panel_row(
                    "KV cache type",
                    "Precision of the attention cache. Lower uses less VRAM at a small cost in quality.",
                    div()
                        .w(px(150.))
                        .child(clean_select(&self.cache_k_select, true, window, cx)),
                )
                .into_any_element(),
            );
        }
        if want("vision mmproj projector image") {
            let mmproj_value = self.mmproj_input.read(cx).value().to_string();
            let mmproj_tooltip = mmproj_value.clone();
            let has_mmproj = !mmproj_value.trim().is_empty();
            let vision_weak = panel_weak.clone();
            let mmproj_target = self.mmproj_input.clone();
            memory.push(
                panel_row(
                    "Vision",
                    "Lets the model read images. Needs an mmproj file; link one here, or clear it to turn vision off.",
                    h_flex()
                        .w(px(206.))
                        .gap(px(4.))
                        .items_center()
                        .justify_end()
                        .when(!has_mmproj, |row| {
                            row.child(
                                crate::ui::btn("panel-link-mmproj")
                                    .small()
                                    .label("Link file")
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
                        })
                        .when(has_mmproj, |row| {
                            row.child(
                                div()
                                    .id("panel-mmproj-path")
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(text_muted())
                                    .tooltip(move |window, cx| {
                                        build_hint_tooltip(mmproj_tooltip.clone().into(), window, cx)
                                    })
                                    .child(mmproj_value),
                            )
                            .child(
                                crate::ui::btn("panel-clear-mmproj")
                                    .xsmall()
                                    .ghost()
                                    .icon(LucideIcon::X)
                                    .tooltip("Clear the vision projector")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.mmproj_input.update(cx, |input, cx| {
                                            input.set_value("", window, cx);
                                        });
                                        cx.notify();
                                    })),
                            )
                        })
                        .child(switch_box(clean_switch(
                            "panel-vision-sw",
                            has_mmproj,
                            move |checked, _, cx| {
                                let weak = vision_weak.clone();
                                let target = mmproj_target.clone();
                                let _ = weak.update_in(cx, |this, window, cx| {
                                    if *checked {
                                        this.link_file_dialog(
                                            "Select Vision Projector (mmproj)",
                                            target,
                                            window,
                                            cx,
                                        );
                                    } else {
                                        this.mmproj_input.update(cx, |input, cx| {
                                            input.set_value("", window, cx)
                                        });
                                        cx.notify();
                                    }
                                });
                            },
                            window,
                            cx,
                        ))),
                )
                .into_any_element(),
            );
        }
        if show_advanced && want("memory map mmap") {
            memory.push(
                panel_row(
                    "Memory map",
                    "Maps the file instead of copying it into RAM. Turn off if the disk is slow.",
                    switch_box(clean_switch(
                        "panel-no-mmap",
                        !self.no_mmap,
                        {
                            let weak = panel_weak.clone();
                            move |checked, _, cx| {
                                let _ = weak.update(cx, |this, cx| {
                                    this.no_mmap = !*checked;
                                    cx.notify();
                                });
                            }
                        },
                        window,
                        cx,
                    )),
                )
                .into_any_element(),
            );
        }
        if show_advanced && want("memory lock mlock ram") {
            memory.push(
                panel_row(
                    "Memory lock",
                    "Keeps weights in RAM so the OS cannot swap them out.",
                    switch_box(clean_switch(
                        "panel-mlock",
                        self.mlock,
                        {
                            let weak = panel_weak.clone();
                            move |checked, _, cx| {
                                let _ = weak.update(cx, |this, cx| {
                                    this.mlock = *checked;
                                    cx.notify();
                                });
                            }
                        },
                        window,
                        cx,
                    )),
                )
                .into_any_element(),
            );
        }
        if !memory.is_empty() {
            groups.push(("Memory", memory));
        }

        let mut speed: Vec<AnyElement> = Vec::new();
        if want("cpu threads -t") {
            speed.push(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap(px(4.))
                    .px(px(8.))
                    .py(px(5.))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(div().text_xs().text_color(secondary).child("CPU threads"))
                            .child(
                                div()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(text_primary())
                                    .child(self.cpu_threads.to_string()),
                            ),
                    )
                    .child(Slider::new(&self.threads_slider))
                    .into_any_element(),
            );
        }
        if want("flash attention fa") {
            speed.push(
                panel_row(
                    "Flash attention",
                    "Faster attention with less memory on supported backends.",
                    switch_box(clean_switch(
                        "panel-flash-attn-sw",
                        self.flash_attention,
                        {
                            let weak = panel_weak.clone();
                            move |checked, _, cx| {
                                let _ = weak.update(cx, |this, cx| {
                                    this.flash_attention = *checked;
                                    cx.notify();
                                });
                            }
                        },
                        window,
                        cx,
                    )),
                )
                .into_any_element(),
            );
        }
        if show_advanced && want("batch size -b prompt") {
            speed.push(
                panel_row(
                    "Batch size",
                    "Tokens processed per step while reading the prompt.",
                    div()
                        .w(px(104.))
                        .child(clean_input(&self.batch_input, window, cx)),
                )
                .into_any_element(),
            );
        }
        if show_advanced && want("micro batch -ub physical") {
            speed.push(
                panel_row(
                    "Micro-batch",
                    "Physical batch size. Lower it if you run out of memory.",
                    div()
                        .w(px(104.))
                        .child(clean_input(&self.micro_batch_input, window, cx)),
                )
                .into_any_element(),
            );
        }
        if want("parallel slots -np requests") {
            speed.push(
                panel_row(
                    "Parallel slots",
                    "Requests served at once. The context is shared between slots.",
                    div()
                        .w(px(104.))
                        .child(clean_input(&self.parallel_slots_input, window, cx)),
                )
                .into_any_element(),
            );
        }
        if show_advanced && want("continuous batching -cb") {
            speed.push(
                panel_row(
                    "Continuous batching",
                    "Lets slots share each step. Keep on when using more than one slot.",
                    switch_box(clean_switch(
                        "panel-cont-batching",
                        self.cont_batching,
                        {
                            let weak = panel_weak.clone();
                            move |checked, _, cx| {
                                let _ = weak.update(cx, |this, cx| {
                                    this.cont_batching = *checked;
                                    cx.notify();
                                });
                            }
                        },
                        window,
                        cx,
                    )),
                )
                .into_any_element(),
            );
        }
        if !speed.is_empty() {
            groups.push(("Speed", speed));
        }

        let mut server: Vec<AnyElement> = Vec::new();
        if want("host bind address lan") {
            server.push(
                panel_row(
                    "Host",
                    "Address the server listens on. 127.0.0.1 keeps it local.",
                    div()
                        .w(px(150.))
                        .child(clean_input(&self.host_input, window, cx)),
                )
                .into_any_element(),
            );
            if lan_host {
                server.push(
                    h_flex()
                        .w_full()
                        .px(px(8.))
                        .pb(px(4.))
                        .text_xs()
                        .text_color(warning())
                        .child("LAN bind: starting will ask you to confirm.")
                        .into_any_element(),
                );
            }
        }
        if want("port") {
            server.push(
                panel_row(
                    "Port",
                    "Port the server listens on. Each instance gets its own.",
                    div()
                        .w(px(104.))
                        .child(clean_input(&self.port_input, window, cx)),
                )
                .into_any_element(),
            );
        }
        if want("metrics prometheus stats") {
            server.push(
                panel_row(
                    "Metrics",
                    "Exposes /metrics. Overview live stats need this on.",
                    accent_badge("Always on"),
                )
                .into_any_element(),
            );
        }
        if want("embeddings -embedding endpoint") {
            server.push(
                panel_row(
                    "Embeddings",
                    "Enables the embeddings endpoint.",
                    switch_box(clean_switch(
                        "panel-embedding",
                        self.enable_embedding,
                        {
                            let weak = panel_weak.clone();
                            move |checked, _, cx| {
                                let _ = weak.update(cx, |this, cx| {
                                    this.enable_embedding = *checked;
                                    cx.notify();
                                });
                            }
                        },
                        window,
                        cx,
                    )),
                )
                .into_any_element(),
            );
        }
        if want("http threads") {
            server.push(
                panel_row(
                    "HTTP threads",
                    "Threads handling HTTP requests. 0 lets the backend decide.",
                    div()
                        .w(px(104.))
                        .child(clean_input(&self.threads_http_input, window, cx)),
                )
                .into_any_element(),
            );
        }
        if want("batch threads -tb") {
            server.push(
                panel_row(
                    "Batch threads",
                    "Threads used for prompt processing. 0 lets the backend decide.",
                    div()
                        .w(px(104.))
                        .child(clean_input(&self.threads_batch_input, window, cx)),
                )
                .into_any_element(),
            );
        }
        if want("router mode models path") {
            server.push(
                panel_row(
                    "Router mode",
                    "Serves every model in a folder from one server and loads them on demand.",
                    switch_box(clean_switch(
                        "panel-router-mode-sw",
                        self.router_mode,
                        {
                            let weak = panel_weak.clone();
                            move |checked, _, cx| {
                                let _ = weak.update(cx, |this, cx| {
                                    this.router_mode = *checked;
                                    cx.notify();
                                });
                            }
                        },
                        window,
                        cx,
                    )),
                )
                .into_any_element(),
            );
            if self.router_mode {
                server.push(
                    h_flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(6.))
                        .items_center()
                        .px(px(8.))
                        .pb(px(4.))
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
                                .xsmall()
                                .label("Settings")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.active_tab = Tab::Settings;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                );
            }
        }
        if show_advanced && !server.is_empty() {
            groups.push(("Server", server));
        }

        {
            let mut sampling: Vec<AnyElement> = Vec::new();
            if want("temperature --temp") {
                sampling.push(
                    panel_row(
                        "Temperature",
                        "Higher is more random. Clients such as WebUI often override this default.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.temp_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if want("top p --top-p") {
                sampling.push(
                    panel_row(
                        "Top P",
                        "Keeps the smallest set of tokens whose probability adds up to this value.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.top_p_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if want("top k --top-k") {
                sampling.push(
                    panel_row(
                        "Top K",
                        "Only the K most likely tokens are considered.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.top_k_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if want("min p --min-p") {
                sampling.push(
                    panel_row(
                        "Min P",
                        "Drops tokens below this share of the top token probability.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.min_p_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("typical p --typical") {
                sampling.push(
                    panel_row(
                        "Typical P",
                        "Prefers tokens that are as surprising as the average. 1 turns it off.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.typical_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("repeat penalty") {
                sampling.push(
                    panel_row(
                        "Repeat penalty",
                        "Values above 1 discourage repeating text.",
                        div().w(px(104.)).child(clean_input(
                            &self.repeat_penalty_input,
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("repeat last n window") {
                sampling.push(
                    panel_row(
                        "Repeat window",
                        "How many recent tokens the repeat penalty looks at.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.repeat_last_n_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("presence penalty") {
                sampling.push(
                    panel_row(
                        "Presence penalty",
                        "Penalizes tokens that already appeared.",
                        div().w(px(104.)).child(clean_input(
                            &self.presence_penalty_input,
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("frequency penalty") {
                sampling.push(
                    panel_row(
                        "Frequency penalty",
                        "Penalizes tokens by how often they appeared.",
                        div().w(px(104.)).child(clean_input(
                            &self.frequency_penalty_input,
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("seed --seed") {
                sampling.push(
                    panel_row(
                        "Seed",
                        "Fixed seed for repeatable output. -1 is random.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.seed_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("max tokens -n predict") {
                sampling.push(
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(6.))
                        .px(px(8.))
                        .py(px(5.))
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .items_center()
                                .child(div().text_xs().text_color(secondary).child("Max tokens"))
                                .child(div().w(px(104.)).child(clean_input(
                                    &self.max_predict_input,
                                    window,
                                    cx,
                                ))),
                        )
                        .child(
                            h_flex().flex_wrap().gap(px(4.)).children(
                                max_pred_presets.into_iter().enumerate().map(
                                    |(i, (label, val))| {
                                        let active = current_max_pred == val;
                                        let value = val.to_string();
                                        preset_pill(("panel-maxpill", i), label, active, cx)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.max_predict_input.update(cx, |state, cx| {
                                                    state.set_value(value.clone(), window, cx);
                                                });
                                                cx.notify();
                                            }))
                                    },
                                ),
                            ),
                        )
                        .into_any_element(),
                );
            }
            if !sampling.is_empty() {
                groups.push(("Sampling", sampling));
            }

            let mut thinking: Vec<AnyElement> = Vec::new();
            if show_advanced && want("reasoning format --reasoning-format") {
                thinking.push(
                    panel_row(
                        "Reasoning format",
                        "How thinking text is returned to clients.",
                        div().w(px(150.)).child(clean_select(
                            &self.reasoning_format_select,
                            true,
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if want("reasoning effort") {
                thinking.push(
                    panel_row(
                        "Reasoning effort",
                        "How long the model thinks. Higher is slower and often more accurate.",
                        div().w(px(150.)).child(clean_select(
                            &self.reasoning_effort_select,
                            true,
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("jinja chat template") {
                thinking.push(
                    panel_row(
                        "Chat template (Jinja)",
                        "Uses the template stored in the model file.",
                        switch_box(clean_switch(
                            "panel-jinja",
                            self.enable_jinja,
                            {
                                let weak = panel_weak.clone();
                                move |checked, _, cx| {
                                    let _ = weak.update(cx, |this, cx| {
                                        this.enable_jinja = *checked;
                                        cx.notify();
                                    });
                                }
                            },
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if !thinking.is_empty() {
                groups.push(("Thinking", thinking));
            }

            let mut multi_gpu: Vec<AnyElement> = Vec::new();
            let mut context_ext: Vec<AnyElement> = Vec::new();
            if show_advanced && want("rope scaling") {
                context_ext.push(
                    panel_row(
                        "RoPE scaling",
                        "Method for running past the trained context length.",
                        div().w(px(150.)).child(clean_select(
                            &self.rope_scaling_select,
                            true,
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("rope scale factor") {
                context_ext.push(
                    panel_row(
                        "RoPE scale",
                        "Context scaling factor.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.rope_scale_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("rope base frequency") {
                context_ext.push(
                    panel_row(
                        "RoPE base",
                        "Base frequency override.",
                        div().w(px(104.)).child(clean_input(
                            &self.rope_freq_base_input,
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if want("main gpu multi-gpu") {
                multi_gpu.push(
                    panel_row(
                        "Main GPU",
                        "GPU that holds scratch buffers and the vision projector.",
                        div()
                            .w(px(104.))
                            .child(clean_input(&self.main_gpu_input, window, cx)),
                    )
                    .into_any_element(),
                );
            }
            if want("split mode multi-gpu") {
                multi_gpu.push(
                    panel_row(
                        "Split mode",
                        "How the model is divided between GPUs.",
                        div().w(px(150.)).child(clean_select(
                            &self.split_mode_select,
                            true,
                            window,
                            cx,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if self.gpu_devices.len() > 1 && !multi_gpu.is_empty() {
                groups.push(("Multi-GPU", multi_gpu));
            }
            if !context_ext.is_empty() {
                groups.push(("Context extension", context_ext));
            }

            let mut speculative: Vec<AnyElement> = Vec::new();
            if show_advanced && want("draft model -md speculative") {
                speculative.push(
                    panel_row(
                        "Draft model",
                        "Small model used to guess tokens ahead.",
                        h_flex()
                            .w(px(206.))
                            .gap(px(4.))
                            .items_center()
                            .child(div().flex_1().min_w_0().child(clean_input(
                                &self.draft_model_input,
                                window,
                                cx,
                            )))
                            .child(
                                crate::ui::btn("panel-browse-draft")
                                    .xsmall()
                                    .icon(LucideIcon::FolderInput)
                                    .tooltip("Link a draft model (GGUF)")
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
                                    .xsmall()
                                    .icon(LucideIcon::X)
                                    .tooltip("Clear the draft model")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.draft_model_input.update(cx, |input, cx| {
                                            input.set_value("", window, cx);
                                        });
                                        cx.notify();
                                    })),
                            ),
                    )
                    .into_any_element(),
                );
            }
            if !speculative.is_empty() {
                groups.push(("Speculative decoding", speculative));
            }

            if show_advanced && want("lora adapters") {
                let mut adapters: Vec<AnyElement> = Vec::new();
                if lora_adapters.is_empty() {
                    adapters.push(
                        div()
                            .w_full()
                            .px(px(8.))
                            .py(px(5.))
                            .text_xs()
                            .text_color(muted)
                            .child("No LoRA adapters linked.")
                            .into_any_element(),
                    );
                }
                for adapter in &lora_adapters {
                    adapters.push(
                        div()
                            .w_full()
                            .min_w_0()
                            .truncate()
                            .px(px(8.))
                            .py(px(3.))
                            .font_family("Consolas")
                            .text_xs()
                            .text_color(muted)
                            .child(format!(
                                "{} · scale {:.2} · {}",
                                adapter.path,
                                adapter.scale,
                                if adapter.enabled {
                                    "enabled"
                                } else {
                                    "disabled"
                                }
                            ))
                            .into_any_element(),
                    );
                }
                adapters.push(
                    div()
                        .w_full()
                        .px(px(8.))
                        .pb(px(4.))
                        .text_xs()
                        .text_color(muted)
                        .child("Saved adapters are preserved when you save.")
                        .into_any_element(),
                );
                groups.push(("Adapters", adapters));
            }

            if want("extra arguments") {
                groups.push((
                    "Extra arguments",
                    vec![
                        v_flex()
                            .w_full()
                            .min_w_0()
                            .gap(px(4.))
                            .px(px(8.))
                            .py(px(5.))
                            .child(
                                Textarea::new(&self.extra_args_input)
                                    .small()
                                    .h(px(72.))
                                    .font_family("Consolas")
                                    .text_xs(),
                            )
                            .child(div().text_xs().text_color(muted).child(
                                "Passed to llama-server as-is. Flags this app owns are refused.",
                            ))
                            .into_any_element(),
                    ],
                ));
            }
        }

        groups.sort_by_key(|(label, _)| match *label {
            "Memory" => 0,
            "Multi-GPU" => 1,
            "Thinking" => 2,
            "Speed" => 3,
            "Sampling" => 4,
            "Server" => 5,
            "Context extension" => 6,
            "Speculative decoding" => 7,
            "Adapters" => 8,
            "Extra arguments" => 9,
            _ => 10,
        });
        let no_match = groups.is_empty() && !query.is_empty();

        panel
            .child(
                v_flex()
                    .flex_shrink_0()
                    .w_full()
                    .min_w_0()
                    .gap(px(10.))
                    .p(px(14.))
                    .border_b_1()
                    .border_color(border_subtle())
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(1.))
                                    .child(div().text_xs().text_color(muted).child("Run settings"))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_sm()
                                            .font_semibold()
                                            .child(format!("{} / Default", model.filename)),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .flex_shrink_0()
                                    .gap(px(6.))
                                    .items_center()
                                    .child(div().text_xs().text_color(muted).child("Advanced"))
                                    .child(advanced_sw),
                            ),
                    )
                    .when(same_filename, |panel| {
                        panel.child(
                            div()
                                .px(px(14.))
                                .pb(px(2.))
                                .text_xs()
                                .text_color(warning())
                                .child("Duplicate filename shares a config."),
                        )
                    })
                    .child(estimate)
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .gap(px(8.))
                            .items_center()
                            .child(div().flex_1().min_w_0().child(clean_input(
                                &self.panel_search,
                                window,
                                cx,
                            )))
                            .child(
                                crate::ui::btn("panel-fit-vram")
                                    .small()
                                    .label("Fit to VRAM")
                                    .tooltip("Lower context until the estimate fits free VRAM")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let free = this.launcher_plan(cx).free;
                                        if let Some(fit) = this.fit_context(cx, free) {
                                            this.context_input.update(cx, |input, cx| {
                                                input.set_value(fit.to_string(), window, cx)
                                            });
                                            this.sync_ctx_slider(window, cx);
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                crate::ui::btn("panel-autodetect")
                                    .small()
                                    .ghost()
                                    .icon(LucideIcon::Sparkles)
                                    .tooltip(
                                        "Read context, layers and vision from the GGUF metadata",
                                    )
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
                    .px(px(6.))
                    .py(px(2.))
                    .overflow_y_scrollbar()
                    .children(
                        groups
                            .into_iter()
                            .map(|(label, rows)| panel_group(label, rows, cx)),
                    )
                    .when(no_match, |scroll| {
                        scroll.child(
                            div()
                                .w_full()
                                .px(px(8.))
                                .py(px(16.))
                                .text_xs()
                                .text_color(muted)
                                .child("No settings match"),
                        )
                    }),
            )
            .child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(border_subtle())
                    .p(px(12.))
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_xs()
                                    .when(dirty, |d| d.font_semibold())
                                    .text_color(if dirty { text_primary() } else { muted })
                                    .child(if dirty {
                                        "Unsaved changes"
                                    } else {
                                        "All changes saved"
                                    }),
                            )
                            .when(is_running && dirty, |row| {
                                row.child(
                                    crate::ui::btn("panel-reload-model")
                                        .small()
                                        .label("Reload model")
                                        .icon(LucideIcon::RefreshCw)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let running_id = this
                                                .selected_model_path
                                                .as_deref()
                                                .and_then(|path| {
                                                    this.instances
                                                        .iter()
                                                        .find(|instance| {
                                                            instance.model_path == path
                                                        })
                                                        .map(|instance| instance.id)
                                                });
                                            if let Some(id) = running_id {
                                                this.stop_instance(id, cx);
                                                this.start_instance(cx);
                                            }
                                        })),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .gap(px(8.))
                            .items_center()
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
                            .child(div().flex_1())
                            .child(
                                crate::ui::btn("panel-profile-save-foot")
                                    .small()
                                    .label("Save as new profile")
                                    .disabled(true)
                                    .tooltip("Named profiles are not available yet."),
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

// ---------------------------------------------------------------------------
// Model catalog table
// ---------------------------------------------------------------------------

/// One row of the Models DataTable. The row set is rebuilt by
/// `LlamaManagerApp::sync_models_table` whenever the catalog, the search text
/// or the run status changes.
#[derive(Clone, PartialEq)]
pub struct ModelRow {
    pub path: String,
    pub filename: String,
    pub quant: String,
    pub size: String,
    pub is_external: bool,
    pub status: String,
}

/// Delegate for the Models catalog table. Sorting and the visible column set
/// live here; row actions are forwarded to the app through a weak handle.
pub struct ModelsTableDelegate {
    app: WeakEntity<LlamaManagerApp>,
    base: Vec<ModelRow>,
    rows: Vec<ModelRow>,
    sort_col: usize,
    sort: ColumnSort,
}

impl ModelsTableDelegate {
    pub fn new(app: WeakEntity<LlamaManagerApp>) -> Self {
        Self {
            app,
            base: Vec::new(),
            rows: Vec::new(),
            sort_col: 0,
            sort: ColumnSort::Default,
        }
    }

    pub fn rows(&self) -> &[ModelRow] {
        &self.rows
    }

    pub fn set_rows(&mut self, rows: Vec<ModelRow>) {
        self.base = rows;
        self.rows = self.base.clone();
        self.apply_sort();
    }

    pub fn row_path(&self, index: usize) -> Option<String> {
        self.rows.get(index).map(|row| row.path.clone())
    }

    pub fn row_index(&self, path: &str) -> Option<usize> {
        self.rows.iter().position(|row| row.path == path)
    }

    fn apply_sort(&mut self) {
        let mut rows = self.base.clone();
        let col = self.sort_col;
        match self.sort {
            ColumnSort::Ascending => rows.sort_by(|a, b| compare_rows(col, a, b)),
            ColumnSort::Descending => rows.sort_by(|a, b| compare_rows(col, b, a)),
            ColumnSort::Default => {}
        }
        self.rows = rows;
    }
}

impl TableDelegate for ModelsTableDelegate {
    fn columns_count(&self, _: &App) -> usize {
        5
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        match col_ix {
            0 => Column::new("name", "Name")
                .width(px(240.))
                .min_width(px(150.))
                .sortable(),
            1 => Column::new("quant", "Quant")
                .width(px(84.))
                .min_width(px(72.))
                .sortable(),
            2 => Column::new("size", "Size")
                .width(px(80.))
                .min_width(px(68.))
                .sortable(),
            3 => Column::new("status", "Status")
                .width(px(112.))
                .min_width(px(100.))
                .sortable(),
            _ => Column::new("actions", "").width(px(76.)).min_width(px(76.)),
        }
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        self.sort_col = col_ix;
        self.sort = sort;
        self.apply_sort();
        cx.notify();
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let Some(row) = self.rows.get(row_ix).cloned() else {
            return div().into_any_element();
        };
        match col_ix {
            0 => h_flex()
                .w_full()
                .min_w_0()
                .h_full()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .font_medium()
                        .text_color(text_primary())
                        .child(SharedString::from(row.filename.clone())),
                )
                .when(row.is_external, |this| {
                    this.child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(text_muted())
                            .child("external"),
                    )
                })
                .into_any_element(),
            1 => h_flex()
                .size_full()
                .items_center()
                .child(mono_cell(row.quant))
                .into_any_element(),
            2 => h_flex()
                .size_full()
                .items_center()
                .child(mono_cell(row.size))
                .into_any_element(),
            3 => h_flex()
                .size_full()
                .items_center()
                .child(status_pill(
                    row.status.clone(),
                    row.status.starts_with("Running"),
                ))
                .into_any_element(),
            _ => {
                let weak = self.app.clone();
                let config_press = weak.clone();
                let config_path = row.path.clone();
                let delete_path = row.path.clone();
                let delete_name = row.filename.clone();
                let is_external = row.is_external;
                h_flex()
                    .size_full()
                    .items_center()
                    .justify_end()
                    .gap(px(2.))
                    .child(
                        crate::ui::btn(("row-config", row_ix))
                            .xsmall()
                            .ghost()
                            .icon(LucideIcon::Settings2)
                            .tooltip("Open run settings")
                            .on_click(move |_, window, cx| {
                                let _ = config_press.update(cx, |app, cx| {
                                    app.open_model_settings(&config_path, window, cx);
                                });
                            }),
                    )
                    .child(
                        crate::ui::btn(("row-delete", row_ix))
                            .xsmall()
                            .ghost()
                            .icon(LucideIcon::Trash)
                            .tooltip("Remove this model")
                            .on_click({
                                move |_, window, cx| {
                                    let _ = weak.update(cx, |app, cx| {
                                        app.confirm_delete_model(
                                            &delete_path,
                                            &delete_name,
                                            is_external,
                                            window,
                                            cx,
                                        );
                                    });
                                }
                            }),
                    )
                    .into_any_element()
            }
        }
    }
}

/// One row of the Profiles DataTable. Named profiles are not persisted yet,
/// so the only row today is the saved default for the selected model.
#[derive(Clone, PartialEq)]
pub struct ProfileRow {
    pub name: String,
    pub port: String,
    pub context: String,
    pub gpu: String,
}

/// Delegate for the Profiles table, mirroring `ModelsTableDelegate` so both
/// cards share the same header, sorting and row treatment.
#[derive(Default)]
pub struct ProfilesTableDelegate {
    base: Vec<ProfileRow>,
    rows: Vec<ProfileRow>,
    sort_col: usize,
    sort: ColumnSort,
}

impl ProfilesTableDelegate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn rows(&self) -> &[ProfileRow] {
        &self.rows
    }

    pub fn set_rows(&mut self, rows: Vec<ProfileRow>) {
        self.base = rows;
        self.rows = self.base.clone();
        self.apply_sort();
    }

    fn apply_sort(&mut self) {
        let mut rows = self.base.clone();
        let col = self.sort_col;
        match self.sort {
            ColumnSort::Ascending => rows.sort_by(|a, b| compare_profile_rows(col, a, b)),
            ColumnSort::Descending => rows.sort_by(|a, b| compare_profile_rows(col, b, a)),
            ColumnSort::Default => {}
        }
        self.rows = rows;
    }
}

fn compare_profile_rows(col: usize, a: &ProfileRow, b: &ProfileRow) -> Ordering {
    let (x, y) = match col {
        1 => (a.port.as_str(), b.port.as_str()),
        2 => (a.context.as_str(), b.context.as_str()),
        3 => (a.gpu.as_str(), b.gpu.as_str()),
        _ => (a.name.as_str(), b.name.as_str()),
    };
    match (x.parse::<i64>(), y.parse::<i64>()) {
        (Ok(p), Ok(q)) => p.cmp(&q),
        _ => x.to_lowercase().cmp(&y.to_lowercase()),
    }
}

impl TableDelegate for ProfilesTableDelegate {
    fn columns_count(&self, _: &App) -> usize {
        4
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        match col_ix {
            0 => Column::new("name", "Name")
                .width(px(240.))
                .min_width(px(150.))
                .sortable(),
            1 => Column::new("port", "Port")
                .width(px(104.))
                .min_width(px(84.))
                .sortable(),
            2 => Column::new("context", "Context")
                .width(px(104.))
                .min_width(px(84.))
                .sortable(),
            _ => Column::new("gpu", "GPU")
                .width(px(150.))
                .min_width(px(110.))
                .sortable(),
        }
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        self.sort_col = col_ix;
        self.sort = sort;
        self.apply_sort();
        cx.notify();
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let Some(row) = self.rows.get(row_ix).cloned() else {
            return div().into_any_element();
        };
        match col_ix {
            0 => h_flex()
                .size_full()
                .min_w_0()
                .items_center()
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .font_medium()
                        .text_color(text_primary())
                        .child(SharedString::from(row.name.clone())),
                )
                .into_any_element(),
            1 => h_flex()
                .size_full()
                .items_center()
                .child(mono_cell(row.port))
                .into_any_element(),
            2 => h_flex()
                .size_full()
                .items_center()
                .child(mono_cell(row.context))
                .into_any_element(),
            _ => h_flex()
                .size_full()
                .items_center()
                .child(mono_cell(row.gpu))
                .into_any_element(),
        }
    }
}

impl LlamaManagerApp {
    /// Point the context slider at the ladder step nearest the numeric
    /// input. Called after a config loads and while the input is typed, so
    /// the slider never jumps the value on the next drag.
    pub fn sync_ctx_slider(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(value) = self.context_input.read(cx).value().trim().parse::<i32>() else {
            return;
        };
        let index = ctx_step_index(value) as f32;
        self.ctx_slider
            .update(cx, |slider, cx| slider.set_value(index, window, cx));
    }

    /// Largest ladder context below the current one whose memory estimate
    /// fits the free VRAM, for the demo-style Fit to VRAM action.
    fn fit_context(&self, cx: &App, free: Option<u64>) -> Option<i32> {
        let free = free?;
        let current = self.collect_server_config(cx).context_size;
        for step in CTX_STEPS.iter().rev().filter(|&&step| step < current) {
            let mut cfg = self.collect_server_config(cx);
            cfg.context_size = *step;
            let total = estimate_memory(
                self.launcher_model_size,
                self.launcher_model_params.as_ref(),
                &cfg,
            )
            .total;
            if total.is_some_and(|total| total <= free) {
                return Some(*step);
            }
        }
        (current > CTX_STEPS[0]).then_some(CTX_STEPS[0])
    }

    /// Rebuild the Models table rows from the catalog, the current search text
    /// and the live run status. Safe to call every poll tick: the table only
    /// refreshes when the visible rows actually change.
    pub fn sync_models_table(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.models_table.clone() else {
            return;
        };
        let query = self.models_search.read(cx).value().trim().to_lowercase();
        let rows: Vec<ModelRow> = self
            .local_models
            .iter()
            .filter(|model| {
                query.is_empty()
                    || model.filename.to_lowercase().contains(&query)
                    || model.quant.to_lowercase().contains(&query)
            })
            .map(|model| ModelRow {
                path: model.path.clone(),
                filename: model.filename.to_string(),
                quant: model.quant.to_string(),
                size: model.size.to_string(),
                is_external: model.is_external,
                status: self.model_status_label(&model.path),
            })
            .collect();

        if table.read(cx).delegate().rows() == rows.as_slice() {
            return;
        }
        table.update(cx, |table, cx| {
            table.delegate_mut().set_rows(rows);
            table.refresh(cx);
            cx.notify();
        });
    }

    /// Rebuild the Profiles table row from the selected model's saved config
    /// and the profiles search text. Only the default profile exists today,
    /// so the table holds at most that one row. Called from the profiles
    /// card render so edits in the settings panel stay reflected.
    pub fn sync_profiles_table(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.profiles_table.clone() else {
            return;
        };
        let query = self.profiles_search.read(cx).value().trim().to_lowercase();
        let rows: Vec<ProfileRow> = match self.selected_model() {
            Some(_) if query.is_empty() || "default".contains(&query) => {
                let cfg = self.collect_server_config(cx);
                vec![ProfileRow {
                    name: "Default".to_string(),
                    port: if cfg.port == 0 {
                        "auto".to_string()
                    } else {
                        cfg.port.to_string()
                    },
                    context: if cfg.context_size <= 0 {
                        "Auto".to_string()
                    } else {
                        cfg.context_size.to_string()
                    },
                    gpu: if cfg.execution_mode == "cpu" {
                        "CPU only".to_string()
                    } else if cfg.gpu_layers >= 99 {
                        "Auto".to_string()
                    } else {
                        format!("Manual · {}", cfg.gpu_layers.max(0))
                    },
                }]
            }
            _ => Vec::new(),
        };

        if table.read(cx).delegate().rows() == rows.as_slice() {
            return;
        }
        table.update(cx, |table, cx| {
            table.delegate_mut().set_rows(rows);
            if table.delegate().rows().is_empty() {
                table.clear_selection(cx);
            } else {
                table.set_selected_row(0, cx);
            }
            table.refresh(cx);
            cx.notify();
        });
    }

    /// Keep the table highlight on the model the panel is showing.
    pub fn sync_models_table_selection(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.models_table.clone() else {
            return;
        };
        let selected = self.selected_model_path.clone();
        table.update(cx, |table, cx| {
            let target = selected
                .as_deref()
                .and_then(|path| table.delegate().row_index(path));
            if table.selected_row() == target {
                return;
            }
            match target {
                Some(index) => table.set_selected_row(index, cx),
                None => table.clear_selection(cx),
            }
        });
    }
}

// ---------------------------------------------------------------------------
// Small helpers shared by the Models page
// ---------------------------------------------------------------------------

fn size_gb(size: &str) -> f64 {
    let lower = size.to_ascii_lowercase();
    let number: String = lower
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let value = number.parse::<f64>().unwrap_or(0.0);
    if lower.contains("tb") {
        value * 1024.0
    } else if lower.contains("gb") {
        value
    } else if lower.contains("mb") {
        value / 1024.0
    } else {
        value
    }
}

fn compare_rows(col: usize, a: &ModelRow, b: &ModelRow) -> Ordering {
    match col {
        0 => a.filename.to_lowercase().cmp(&b.filename.to_lowercase()),
        1 => a.quant.to_lowercase().cmp(&b.quant.to_lowercase()),
        2 => size_gb(&a.size)
            .partial_cmp(&size_gb(&b.size))
            .unwrap_or(Ordering::Equal),
        3 => a.status.to_lowercase().cmp(&b.status.to_lowercase()),
        _ => Ordering::Equal,
    }
}

fn bytes_or_dash(bytes: Option<u64>) -> String {
    match bytes {
        Some(value) => format_bytes(value),
        None => "—".to_string(),
    }
}

fn mono_cell(text: impl Into<SharedString>) -> gpui_kit::Div {
    div()
        .min_w_0()
        .truncate()
        .font_family("Consolas")
        .text_xs()
        .text_color(text_secondary())
        .child(text.into())
}

fn meter(fraction: f32, color: gpui_kit::Hsla, over: bool) -> gpui_kit::Div {
    div()
        .w_full()
        .h(px(4.))
        .rounded(px(2.))
        .bg(raised())
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(fraction.clamp(0.0, 1.0)))
                .rounded(px(2.))
                .bg(if over { warning() } else { color }),
        )
}

/// Segmented usage bar (weights / KV / buffers), sized against capacity.
fn meter_segments(segments: &[(u64, gpui_kit::Hsla)], capacity: u64, over: bool) -> gpui_kit::Div {
    let total: u64 = segments.iter().map(|(size, _)| *size).sum();
    let capacity = capacity.max(1);
    h_flex()
        .w_full()
        .h(px(6.))
        .gap(px(1.))
        .rounded(px(3.))
        .bg(raised())
        .overflow_hidden()
        .when(over, |bar| bar.border_1().border_color(warning()))
        .children(segments.iter().map(|(size, color)| {
            div()
                .h_full()
                .min_w_0()
                .w(relative((*size as f32 / capacity as f32).clamp(0.0, 1.0)))
                .bg(*color)
        }))
        .when(total == 0, |bar| bar.child(div().flex_1()))
}

fn switch_box(switch: impl IntoElement) -> gpui_kit::Div {
    div().flex_shrink_0().child(switch)
}

/// Build a settings hint tooltip whose text wraps inside a fixed-width
/// frame. Plain `Tooltip::new` text is measured as one long line, so a
/// max-width on the popup alone does not wrap it and the oversized popup
/// lands far from its trigger. Placement stays the library default:
/// centered on the trigger, above or below as space allows.
fn build_hint_tooltip(hint: SharedString, window: &mut Window, cx: &mut App) -> AnyView {
    Tooltip::element(move |_, _| div().w(px(228.)).child(hint.clone()))
        .max_w(px(260.))
        .build(window, cx)
}

/// One settings row: label plus an info tooltip on the left, the control on
/// the right. Mirrors the demo panel instead of the old card-in-card sections.
/// The info icon stays hidden until the row is hovered (GPUI group hover),
/// matching the demo; its tooltip shows on hovering the icon itself.
fn panel_row(
    label: &'static str,
    hint: &'static str,
    control: impl IntoElement,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    h_flex()
        .id(format!("panel-row:{label}"))
        .group(label)
        .w_full()
        .min_w_0()
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .py(px(5.))
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .text_color(text_secondary())
                        .child(label),
                )
                .child(
                    div()
                        .id(label)
                        .cursor_default()
                        .opacity(0.)
                        .group_hover(label, |style| style.opacity(1.))
                        .tooltip(move |window, cx| build_hint_tooltip(hint.into(), window, cx))
                        .child(
                            Icon::new(LucideIcon::Info)
                                .xsmall()
                                .text_color(text_muted()),
                        ),
                ),
        )
        .child(div().flex_shrink_0().child(control))
}

fn panel_group(label: &'static str, rows: Vec<AnyElement>, cx: &gpui_kit::App) -> gpui_kit::Div {
    let muted = cx.theme().muted_foreground;
    v_flex()
        .w_full()
        .min_w_0()
        .pt(px(6.))
        .child(
            div()
                .px(px(8.))
                .py(px(4.))
                .text_xs()
                .font_semibold()
                .text_color(muted.opacity(0.5))
                .child(label),
        )
        .children(rows)
}

fn preset_pill(
    id: (&'static str, usize),
    label: &'static str,
    active: bool,
    cx: &gpui_kit::App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let sky = primary();
    let muted = cx.theme().muted_foreground;
    div()
        .id(id)
        .px(px(8.))
        .py(px(3.))
        .rounded(px(5.))
        .cursor_pointer()
        .text_xs()
        .border_1()
        .border_color(if active { sky } else { border_subtle() })
        .bg(if active {
            sky.opacity(0.16)
        } else {
            bg_input()
        })
        .text_color(if active { sky } else { muted })
        .child(label)
}
