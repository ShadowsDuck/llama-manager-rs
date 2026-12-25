use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Icon, Selectable as _, Sizable as _,
    button::{Button, ButtonGroup, ButtonVariants as _},
    h_flex,
    scroll::ScrollableElement as _,
    slider::Slider,
    table::{ColumnSort, Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::{
    AnyElement, AnyView, App, Context, ExternalPaths, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    WeakEntity, Window, div, prelude::FluentBuilder as _, px, relative,
};

use crate::LlamaManagerApp;
use crate::backend::log_parse::{estimate_memory, format_bytes};
use crate::models::{ExecMode, Tab, ToastKind};
use crate::ui::theme::{
    RADIUS_BAR_TRACK, RADIUS_CARD, RADIUS_FIELD, RADIUS_SURFACE, accent, bg_card, bg_input,
    border_input, border_subtle, negative_text, primary, raised, step, text_muted, text_primary,
    text_secondary, warning,
};
use crate::ui::{
    accent_badge, clean_input_disableable, clean_input_validated, clean_select_disableable,
    clean_switch_disableable, clean_textarea_validated, status_pill, success_badge,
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

fn fit_context_step(
    current: i32,
    free: u64,
    total_for: impl Fn(i32) -> Option<u64>,
) -> Option<i32> {
    if total_for(current).is_some_and(|total| total <= free) {
        return None;
    }
    for step in CTX_STEPS.iter().rev().filter(|&&step| step < current) {
        if total_for(*step).is_some_and(|total| total <= free) {
            return Some(*step);
        }
    }
    (current > CTX_STEPS[0]).then_some(CTX_STEPS[0])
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
        self.render_models_installed(window, cx).into_any_element()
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
            .child(self.render_command_bar(cx))
    }

    /// Bottom command preview, mirroring the demo footer: the exact
    /// arguments the current panel settings would launch with.
    fn render_command_bar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let scan_disabled = self.models_loading;
        let command = if self.selected_model().is_some() {
            crate::backend::server::build_server_args(
                &self.collect_server_config(cx),
                &crate::backend::server::path_exists,
            )
            .join(" ")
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
            .child({
                let preview = if has_command {
                    SharedString::from(command)
                } else {
                    SharedString::from("Select a model to preview the launch command.")
                };
                div()
                    .id("models-command-preview")
                    .role(Role::Paragraph)
                    .aria_label(preview.clone())
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(if has_command { text_secondary() } else { muted })
                    .child(preview)
            })
            .child(
                crate::ui::btn_disableable("models-copy-command", !has_command || scan_disabled)
                    .small()
                    .label("Copy")
                    .icon(LucideIcon::Copy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                            copy_text.clone(),
                        ));
                        this.push_toast(
                            ToastKind::Info,
                            "Command Copied",
                            "Launch command copied to the clipboard.",
                            window,
                            cx,
                        );
                    })),
            )
    }

    /// Catalog card: one surface, a real card header, and a simple Table body.
    fn render_models_card(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let scan_disabled = self.models_loading;
        let models_dir = self.app_settings.models_dir.clone();
        let has_model_rows = self
            .models_table
            .as_ref()
            .is_some_and(|delegate| !delegate.rows().is_empty());
        let empty_message = if self.models_loading {
            "Scanning models..."
        } else if self.models_table.is_none() {
            "Models table is not ready."
        } else {
            "No models match."
        };

        v_flex()
            .w_full()
            .min_w_0()
            .flex_1()
            .min_h_0()
            .rounded(RADIUS_SURFACE)
            .bg(bg_card())
            .border_1()
            .border_color(border_subtle())
            .overflow_hidden()
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                let dropped: Vec<PathBuf> = paths.paths().to_vec();
                this.import_dropped_paths(dropped, window, cx);
            }))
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
                                    .child(format!("Models ({})", self.local_models.len())),
                            )
                            .child(
                                div()
                                    .id("models-dir-subtitle")
                                    .min_w_0()
                                    .truncate()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(muted)
                                    .tooltip({
                                        let full = models_dir.clone();
                                        move |window, cx| {
                                            build_hint_tooltip(
                                                SharedString::from(full.clone()),
                                                window,
                                                cx,
                                            )
                                        }
                                    })
                                    .child(models_dir.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child("Drop .gguf files here to link them in place."),
                            )
                            .when(self.models_loading && has_model_rows, |this| {
                                this.child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("Scanning models..."),
                                )
                            }),
                    )
                    .child(div().flex_1().min_w_0())
                    .child(
                        crate::ui::btn_disableable("models-dir-settings", scan_disabled)
                            .small()
                            .label("Choose folder")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.browse_models_dir_async(window, cx);
                            })),
                    )
                    .child(
                        crate::ui::btn_disableable("import-gguf-models", scan_disabled)
                            .small()
                            .label("Add file")
                            .icon(LucideIcon::FolderInput)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.import_gguf_async(window, cx);
                            })),
                    )
                    .child(
                        crate::ui::btn_disableable("models-refresh", scan_disabled)
                            .small()
                            .label("Refresh")
                            .icon(LucideIcon::RefreshCw)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.refresh_models_from_disk_async(
                                    window,
                                    cx,
                                    crate::backend_actions::ModelsScanCompletion::KeepSelection,
                                );
                            })),
                    )
                    .child(
                        div()
                            .w(px(200.))
                            .flex_shrink_0()
                            .child(clean_input_disableable(
                                &self.models_search,
                                window,
                                cx,
                                scan_disabled,
                            )),
                    ),
            )
            .child(match &self.models_table {
                Some(delegate) if !delegate.rows().is_empty() => {
                    let rows = delegate.rows().to_vec();
                    let weak = delegate
                        .app
                        .clone()
                        .expect("models table delegate carries an app handle");
                    let selected_path = self.selected_model_path().map(str::to_string);
                    let hovered_cells = self.hovered_model_cells.clone();
                    let select = |path: String| {
                        cx.listener(move |this, _, window, cx| {
                            if this.models_loading {
                                return;
                            }
                            this.select_model_by_path(&path, window, cx);
                        })
                    };
                    div()
                        .id("models-table-scroll")
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .px(px(8.))
                        .pb(px(8.))
                        .overflow_y_scrollbar()
                        .child(
                            Table::new()
                                .bg(bg_card())
                                .text_xs()
                                .child(
                                    TableHeader::new().child(
                                        TableRow::new().children([
                                            self.table_sort_head(
                                                "Name",
                                                0,
                                                None,
                                                SortTarget::Models,
                                                cx,
                                            ),
                                            self.table_sort_head(
                                                "Quant",
                                                1,
                                                Some(px(84.)),
                                                SortTarget::Models,
                                                cx,
                                            ),
                                            self.table_sort_head(
                                                "Size",
                                                2,
                                                Some(px(80.)),
                                                SortTarget::Models,
                                                cx,
                                            ),
                                            self.table_sort_head(
                                                "Status",
                                                3,
                                                Some(px(112.)),
                                                SortTarget::Models,
                                                cx,
                                            ),
                                            TableHead::new()
                                                .w(px(44.))
                                                .min_w(px(44.))
                                                .py(px(8.))
                                                .child(""),
                                        ]),
                                    ),
                                )
                                .child(TableBody::new().children(rows.iter().enumerate().map(
                                    |(row_ix, row)| {
                                        let selected =
                                            selected_path.as_deref() == Some(row.path.as_str());
                                        let hovered =
                                            hovered_cells.iter().any(|(p, _)| p == &row.path);
                                        let hover_row = |path: String, col: u8| {
                                            cx.listener(move |this, hovered, _, cx| {
                                                if this.models_loading {
                                                    return;
                                                }
                                                if *hovered {
                                                    this.hovered_model_cells
                                                        .insert((path.clone(), col));
                                                } else {
                                                    this.hovered_model_cells
                                                        .remove(&(path.clone(), col));
                                                }
                                                cx.notify();
                                            })
                                        };
                                        TableRow::new()
                                            .rounded(RADIUS_CARD)
                                            .when(hovered && !selected, |r| r.bg(raised()))
                                            .when(selected, |r| r.bg(step()))
                                            .child(
                                                TableCell::new().px(px(0.)).py(px(0.)).child(
                                                    h_flex()
                                                        .id(("model-row", row_ix * 4))
                                                        .role(Role::Button)
                                                        .aria_label(SharedString::from(
                                                            row.filename.clone(),
                                                        ))
                                                        .test_support()
                                                        .w_full()
                                                        .h_full()
                                                        .px(px(8.))
                                                        .py(px(7.))
                                                        .items_center()
                                                        .gap(px(6.))
                                                        .focus_visible(|style| {
                                                            style
                                                                .border_1()
                                                                .border_color(
                                                                    crate::ui::theme::focus_ring(),
                                                                )
                                                                .rounded(RADIUS_FIELD)
                                                        })
                                                        .when(!scan_disabled, |cell| {
                                                            cell.cursor_pointer()
                                                        })
                                                        .on_click(select(row.path.clone()))
                                                        .on_hover(hover_row(row.path.clone(), 0))
                                                        .child(
                                                            div()
                                                                .flex_1()
                                                                .min_w_0()
                                                                .truncate()
                                                                .text_xs()
                                                                .font_medium()
                                                                .text_color(text_primary())
                                                                .child(SharedString::from(
                                                                    row.filename.clone(),
                                                                )),
                                                        )
                                                        .when(row.is_external, |cell| {
                                                            cell.child(
                                                                div().flex_shrink_0().child(
                                                                    accent_badge("external"),
                                                                ),
                                                            )
                                                        }),
                                                ),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .w(px(84.))
                                                    .min_w(px(84.))
                                                    .px(px(0.))
                                                    .py(px(0.))
                                                    .child(
                                                        div()
                                                            .id(("model-row", row_ix * 4 + 1))
                                                            .w_full()
                                                            .h_full()
                                                            .px(px(8.))
                                                            .py(px(7.))
                                                            .when(!scan_disabled, |cell| {
                                                                cell.cursor_pointer()
                                                            })
                                                            .on_click(select(row.path.clone()))
                                                            .on_hover(hover_row(
                                                                row.path.clone(),
                                                                1,
                                                            ))
                                                            .child(mono_cell(row.quant.clone())),
                                                    ),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .w(px(80.))
                                                    .min_w(px(80.))
                                                    .px(px(0.))
                                                    .py(px(0.))
                                                    .child(
                                                        div()
                                                            .id(("model-row", row_ix * 4 + 2))
                                                            .w_full()
                                                            .h_full()
                                                            .px(px(8.))
                                                            .py(px(7.))
                                                            .when(!scan_disabled, |cell| {
                                                                cell.cursor_pointer()
                                                            })
                                                            .on_click(select(row.path.clone()))
                                                            .on_hover(hover_row(
                                                                row.path.clone(),
                                                                2,
                                                            ))
                                                            .child(mono_cell(row.size.clone())),
                                                    ),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .w(px(112.))
                                                    .min_w(px(112.))
                                                    .px(px(0.))
                                                    .py(px(0.))
                                                    .child(
                                                        div()
                                                            .id(("model-row", row_ix * 4 + 3))
                                                            .w_full()
                                                            .h_full()
                                                            .px(px(8.))
                                                            .py(px(7.))
                                                            .when(!scan_disabled, |cell| {
                                                                cell.cursor_pointer()
                                                            })
                                                            .on_click(select(row.path.clone()))
                                                            .on_hover(hover_row(
                                                                row.path.clone(),
                                                                3,
                                                            ))
                                                            .child(
                                                                h_flex()
                                                                    .items_center()
                                                                    .gap(px(6.))
                                                                    .when(
                                                                        row.status
                                                                            .starts_with("Running"),
                                                                        |this| {
                                                                            this.child(
                                                                                div()
                                                                                    .size(px(6.))
                                                                                    .rounded_full()
                                                                                    .bg(accent()),
                                                                            )
                                                                        },
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .font_family("Consolas")
                                                                            .text_xs()
                                                                            .text_color(
                                                                                if row
                                                                                    .status
                                                                                    .starts_with(
                                                                                        "Running",
                                                                                    )
                                                                                {
                                                                                    text_secondary()
                                                                                } else {
                                                                                    text_muted()
                                                                                },
                                                                            )
                                                                            .child(
                                                                                row.status.clone(),
                                                                            ),
                                                                    ),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .w(px(44.))
                                                    .min_w(px(44.))
                                                    .px(px(0.))
                                                    .py(px(0.))
                                                    .child(models_actions_cell(
                                                        weak.clone(),
                                                        row,
                                                        row_ix,
                                                        scan_disabled,
                                                        cx,
                                                    )),
                                            )
                                    },
                                ))),
                        )
                        .into_any_element()
                }
                Some(_) => div()
                    .id("models-empty")
                    .role(Role::Paragraph)
                    .aria_label(empty_message)
                    .test_support()
                    .flex_1()
                    .min_h_0()
                    .p(px(16.))
                    .text_xs()
                    .text_color(muted)
                    .child(empty_message)
                    .into_any_element(),
                None => div()
                    .id("models-empty")
                    .role(Role::Paragraph)
                    .aria_label(empty_message)
                    .test_support()
                    .flex_1()
                    .min_h_0()
                    .p(px(16.))
                    .text_xs()
                    .text_color(muted)
                    .child(empty_message)
                    .into_any_element(),
            })
    }

    fn render_profiles_card(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let scan_disabled = self.models_loading;
        let selected = self.selected_model().cloned();
        let subtitle = match &selected {
            Some(model) => model.filename.to_string(),
            None => "Select a model to see its default profile".to_string(),
        };
        self.sync_profiles_table(cx);
        let empty_msg = if selected.is_none() {
            "Select a model to see its default profile."
        } else if self.model_profiles().is_none() {
            "Loading profiles..."
        } else {
            "No profiles match the search."
        };

        let body: AnyElement = match &self.profiles_table {
            Some(delegate) if !delegate.rows().is_empty() => {
                let rows = delegate.rows().to_vec();
                let hovered_cells = self.hovered_model_cells.clone();
                div()
                    .id("profiles-table-scroll")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .px(px(8.))
                    .pb(px(8.))
                    .overflow_y_scrollbar()
                    .child(
                        Table::new()
                            .bg(bg_card())
                            .text_xs()
                            .child(
                                TableHeader::new().child(
                                    TableRow::new().children([
                                        self.table_sort_head(
                                            "Name",
                                            0,
                                            None,
                                            SortTarget::Profiles,
                                            cx,
                                        ),
                                        self.table_sort_head(
                                            "Port",
                                            1,
                                            Some(px(104.)),
                                            SortTarget::Profiles,
                                            cx,
                                        ),
                                        self.table_sort_head(
                                            "Context",
                                            2,
                                            Some(px(104.)),
                                            SortTarget::Profiles,
                                            cx,
                                        ),
                                        self.table_sort_head(
                                            "GPU",
                                            3,
                                            Some(px(150.)),
                                            SortTarget::Profiles,
                                            cx,
                                        ),
                                        TableHead::new()
                                            .w(px(76.))
                                            .min_w(px(76.))
                                            .py(px(8.))
                                            .child(""),
                                    ]),
                                ),
                            )
                            .child(TableBody::new().children(rows.iter().enumerate().map(
                                |(row_ix, row)| {
                                    let selected = row.is_active;
                                    let hover_key = format!("profile:{}", row.id);
                                    let hovered =
                                        hovered_cells.iter().any(|(key, _)| key == &hover_key);
                                    let hover_row = |key: String, col: u8| {
                                        cx.listener(move |this, hovered, _, cx| {
                                            if this.models_loading {
                                                return;
                                            }
                                            if *hovered {
                                                this.hovered_model_cells.insert((key.clone(), col));
                                            } else {
                                                this.hovered_model_cells
                                                    .remove(&(key.clone(), col));
                                            }
                                            cx.notify();
                                        })
                                    };
                                    let switch = |id: String| {
                                        cx.listener(move |this, _, window, cx| {
                                            if this.models_loading {
                                                return;
                                            }
                                            this.switch_model_profile(&id, window, cx);
                                        })
                                    };
                                    TableRow::new()
                                        .rounded(RADIUS_CARD)
                                        .when(hovered && !selected, |r| r.bg(raised()))
                                        .when(selected, |r| r.bg(step()))
                                        .children([
                                            TableCell::new().px(px(0.)).py(px(0.)).child(
                                                h_flex()
                                                    .id(("profile-row", row_ix * 4))
                                                    .role(Role::Button)
                                                    .aria_label(if row.is_active {
                                                        format!("{} (Active)", row.name)
                                                    } else {
                                                        row.name.clone()
                                                    })
                                                    .test_support()
                                                    .w_full()
                                                    .h_full()
                                                    .px(px(8.))
                                                    .py(px(7.))
                                                    .items_center()
                                                    .gap(px(6.))
                                                    .focus_visible(|style| {
                                                        style
                                                            .border_1()
                                                            .border_color(
                                                                crate::ui::theme::focus_ring(),
                                                            )
                                                            .rounded(RADIUS_FIELD)
                                                    })
                                                    .when(!scan_disabled, |cell| {
                                                        cell.cursor_pointer()
                                                    })
                                                    .on_click(switch(row.id.clone()))
                                                    .on_hover(hover_row(hover_key.clone(), 0))
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .truncate()
                                                            .text_xs()
                                                            .font_medium()
                                                            .text_color(text_primary())
                                                            .child(SharedString::from(
                                                                row.name.clone(),
                                                            )),
                                                    )
                                                    .when(row.is_active, |cell| {
                                                        cell.child(
                                                            div()
                                                                .flex_shrink_0()
                                                                .child(success_badge("Active")),
                                                        )
                                                    }),
                                            ),
                                            TableCell::new()
                                                .w(px(104.))
                                                .min_w(px(104.))
                                                .px(px(0.))
                                                .py(px(0.))
                                                .child(
                                                    div()
                                                        .id(("profile-row", row_ix * 4 + 1))
                                                        .w_full()
                                                        .h_full()
                                                        .px(px(8.))
                                                        .py(px(7.))
                                                        .when(!scan_disabled, |cell| {
                                                            cell.cursor_pointer()
                                                        })
                                                        .on_click(switch(row.id.clone()))
                                                        .on_hover(hover_row(hover_key.clone(), 1))
                                                        .child(mono_cell(row.port.clone())),
                                                ),
                                            TableCell::new()
                                                .w(px(104.))
                                                .min_w(px(104.))
                                                .px(px(0.))
                                                .py(px(0.))
                                                .child(
                                                    div()
                                                        .id(("profile-row", row_ix * 4 + 2))
                                                        .w_full()
                                                        .h_full()
                                                        .px(px(8.))
                                                        .py(px(7.))
                                                        .when(!scan_disabled, |cell| {
                                                            cell.cursor_pointer()
                                                        })
                                                        .on_click(switch(row.id.clone()))
                                                        .on_hover(hover_row(hover_key.clone(), 2))
                                                        .child(mono_cell(row.context.clone())),
                                                ),
                                            TableCell::new()
                                                .w(px(150.))
                                                .min_w(px(150.))
                                                .px(px(0.))
                                                .py(px(0.))
                                                .child(
                                                    div()
                                                        .id(("profile-row", row_ix * 4 + 3))
                                                        .w_full()
                                                        .h_full()
                                                        .px(px(8.))
                                                        .py(px(7.))
                                                        .when(!scan_disabled, |cell| {
                                                            cell.cursor_pointer()
                                                        })
                                                        .on_click(switch(row.id.clone()))
                                                        .on_hover(hover_row(hover_key.clone(), 3))
                                                        .child(mono_cell(row.gpu.clone())),
                                                ),
                                            TableCell::new()
                                                .w(px(76.))
                                                .min_w(px(76.))
                                                .px(px(0.))
                                                .py(px(0.))
                                                .child(profiles_actions_cell(
                                                    row,
                                                    row_ix,
                                                    scan_disabled,
                                                    cx,
                                                )),
                                        ])
                                },
                            ))),
                    )
                    .into_any_element()
            }
            _ => div()
                .id("models-profiles-empty")
                .role(Role::Paragraph)
                .aria_label(empty_msg)
                .test_support()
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
            .rounded(RADIUS_SURFACE)
            .bg(bg_card())
            .border_1()
            .border_color(border_subtle())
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
                    .child(
                        div()
                            .w(px(200.))
                            .flex_shrink_0()
                            .child(clean_input_disableable(
                                &self.profiles_search,
                                window,
                                cx,
                                scan_disabled,
                            )),
                    ),
            )
            .child(body)
    }

    fn render_model_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let scan_disabled = self.models_loading;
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

        let selected_instance = self.selected_model_path().and_then(|path| {
            self.supervisor
                .instances()
                .iter()
                .find(|instance| instance.model_path == path)
                .map(|instance| (instance.id, instance.is_ready()))
        });
        let selected_badge_label = match self.selected_model_path() {
            Some(path) => self.model_status_label(path),
            None => "No model selected".to_string(),
        };
        let selected_instance_id = selected_instance.map(|(id, _)| id);
        let selected_loading = selected_instance.is_some_and(|(_, ready)| !ready);
        let selected_running = selected_instance_id.is_some();
        let mut model_start_btn =
            crate::ui::btn("models-start-stop")
                .small()
                .label(if selected_loading {
                    "Loading"
                } else if selected_running {
                    "Stop"
                } else {
                    "Start"
                });
        if selected_running {
            model_start_btn = model_start_btn.danger().icon(LucideIcon::Square);
        } else {
            model_start_btn = model_start_btn.primary();
        }
        if (selected_running && selected_loading)
            || (!selected_running && (self.models_loading || self.selected_model_path().is_none()))
        {
            model_start_btn = model_start_btn.disabled(true);
        }
        let model_action_bar = h_flex()
            .w_full()
            .flex_shrink_0()
            .justify_between()
            .items_center()
            .gap(px(8.))
            .px(px(14.))
            .py(px(10.))
            .border_b_1()
            .border_color(border_subtle())
            .child(status_pill(
                selected_badge_label,
                selected_running && !selected_loading,
            ))
            .child(
                model_start_btn.on_click(cx.listener(move |this, _, window, cx| {
                    match selected_instance_id {
                        Some(id) => this.stop_instance(id, window, cx),
                        None => this.start_instance(window, cx),
                    }
                })),
            );

        let Some(model) = self.selected_model().cloned() else {
            return panel
                .child(model_action_bar)
                .child(
                    v_flex()
                        .id("models-panel-empty")
                        .role(Role::Paragraph)
                        .aria_label(
                            "Select a model to configure. Saved per-model settings open here when a row is selected.",
                        )
                        .test_support()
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
        let active_profile_name = self
            .model_profiles()
            .map(|set| set.active_profile().name.clone())
            .unwrap_or_else(|| "Default".to_string());
        let is_running = self
            .supervisor
            .instances()
            .iter()
            .any(|i| i.model_path == model.path);
        let lan_host = crate::backend::server::is_lan_bind_host(&self.host_input.read(cx).value());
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
            .profile_session
            .baseline()
            .map(|cfg| cfg.lora_adapters.clone())
            .unwrap_or_default();

        let plan = self.launcher_plan(cx);
        let gpu_index = plan.gpu.or(if self.gpu_devices.len() == 1 {
            Some(0)
        } else {
            None
        });
        let gpu = gpu_index
            .and_then(|index| self.gpu_devices.get(index))
            .cloned();
        let live = self.hw_live.lock().map(|v| v.clone()).unwrap_or_default();

        let advanced_sw = clean_switch_disableable(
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
            scan_disabled,
        );

        // Memory estimate block, mirroring the demo header.
        let mut estimate = v_flex().w_full().min_w_0().gap(px(4.)).child(
            h_flex().w_full().items_center().child(
                crate::ui::btn_disableable("panel-est-toggle", scan_disabled)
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
            let actual_used = capacity.saturating_sub(plan.free.unwrap_or(capacity));
            let reserved: u64 = self
                .supervisor
                .instances()
                .iter()
                .filter(|server| match server.gpu {
                    Some(index) => Some(index) == gpu_index,
                    None => gpu_index == Some(0),
                })
                .filter_map(|server| server.memory_total())
                .sum();
            let other = actual_used.saturating_sub(reserved);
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
                        (plan.estimate.total.unwrap_or(0), accent()),
                        (other, step()),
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
                                "Weights {} · KV {} · Buffers {} · Other {}",
                                bytes_or_dash(plan.estimate.weights),
                                bytes_or_dash(plan.estimate.kv),
                                bytes_or_dash(plan.estimate.buffers),
                                format_bytes(other)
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
                            .mt(px(8.))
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
            let ctx_invalid = self
                .context_input
                .read(cx)
                .value()
                .trim()
                .parse::<i32>()
                .ok()
                .is_none_or(|v| v < 128);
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
                            .child(div().text_xs().text_color(text_primary()).child("Context"))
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
                                    .child(Slider::new(&self.ctx_slider).disabled(scan_disabled)),
                            )
                            .child(
                                div()
                                    .w(px(96.))
                                    .flex_shrink_0()
                                    .child(clean_input_validated(
                                        &self.context_input,
                                        window,
                                        cx,
                                        scan_disabled,
                                        ctx_invalid,
                                    )),
                            ),
                    )
                    .when(ctx_invalid, |col| {
                        col.child(
                            div()
                                .id("panel-ctx-error")
                                .role(Role::Alert)
                                .aria_label("Enter a whole number of at least 128.")
                                .test_support()
                                .text_xs()
                                .text_color(negative_text())
                                .child("Enter a whole number of at least 128."),
                        )
                    })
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
                            .disabled(scan_disabled)
                            .child(
                                crate::ui::btn_disableable("panel-gpu-auto", scan_disabled)
                                    .label("Auto")
                                    .selected(self.exec_mode == ExecMode::GpuOnly),
                            )
                            .child(
                                crate::ui::btn_disableable("panel-gpu-manual", scan_disabled)
                                    .label("Manual")
                                    .selected(self.exec_mode == ExecMode::Custom),
                            )
                            .child(
                                crate::ui::btn_disableable("panel-gpu-cpu", scan_disabled)
                                    .label("CPU only")
                                    .selected(self.exec_mode == ExecMode::CpuOnly),
                            )
                            .on_click({
                                let weak = panel_weak.clone();
                                move |indices, window, cx| {
                                    let _ = weak.update(cx, |this, cx| {
                                        if indices.contains(&0) {
                                            this.exec_mode = ExecMode::GpuOnly;
                                            this.gpu_layers =
                                                crate::backend::server::GPU_LAYERS_ALL_THRESHOLD
                                                    as u32;
                                            this.ngl_slider.update(cx, |slider, cx| {
                                                slider.set_value(
                                                    crate::backend::server::GPU_LAYERS_ALL_THRESHOLD as f32,
                                                    window,
                                                    cx,
                                                );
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
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(text_primary())
                                    .child("GPU layers"),
                            )
                            .child(
                                div()
                                    .w(px(96.))
                                    .h_8()
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .px(px(8.))
                                    .rounded(px(6.))
                                    .bg(bg_input())
                                    .border_1()
                                    .border_color(border_input())
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_right()
                                    .text_color(text_primary())
                                    .child(self.gpu_layers.to_string()),
                            ),
                    )
                    .child(Slider::new(&self.ngl_slider).disabled(scan_disabled))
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
                        .child(clean_select_disableable(&self.cache_k_select, true, window, cx, scan_disabled)),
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
                                crate::ui::btn_disableable("panel-link-mmproj", scan_disabled)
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
                                crate::ui::btn_disableable("panel-clear-mmproj", scan_disabled)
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
                        .child(switch_box(clean_switch_disableable(
                            "panel-vision-sw",
                            has_mmproj,
                            move |checked, window, cx| {
                                let weak = vision_weak.clone();
                                let target = mmproj_target.clone();
                                if let Some(entity) = weak.upgrade() {
                                    entity.update(cx, |this, cx| {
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
                                }
                            },
                            window,
                            cx,
                            scan_disabled,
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
                    switch_box(clean_switch_disableable(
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
                        scan_disabled,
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
                    switch_box(clean_switch_disableable(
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
                        scan_disabled,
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
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(text_primary())
                                    .child("CPU threads"),
                            )
                            .child(
                                div()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(text_primary())
                                    .child(self.cpu_threads.to_string()),
                            ),
                    )
                    .child(Slider::new(&self.threads_slider).disabled(scan_disabled))
                    .into_any_element(),
            );
        }
        if want("flash attention fa") {
            speed.push(
                panel_row(
                    "Flash attention",
                    "Faster attention with less memory on supported backends.",
                    switch_box(clean_switch_disableable(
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
                        scan_disabled,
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
                    div().w(px(104.)).child(clean_input_disableable(
                        &self.batch_input,
                        window,
                        cx,
                        scan_disabled,
                    )),
                )
                .into_any_element(),
            );
        }
        if show_advanced && want("micro batch -ub physical") {
            speed.push(
                panel_row(
                    "Micro-batch",
                    "Physical batch size. Lower it if you run out of memory.",
                    div().w(px(104.)).child(clean_input_disableable(
                        &self.micro_batch_input,
                        window,
                        cx,
                        scan_disabled,
                    )),
                )
                .into_any_element(),
            );
        }
        if want("parallel slots -np requests") {
            speed.push(
                panel_row(
                    "Parallel slots",
                    "Requests served at once. The context is shared between slots.",
                    div().w(px(104.)).child(clean_input_disableable(
                        &self.parallel_slots_input,
                        window,
                        cx,
                        scan_disabled,
                    )),
                )
                .into_any_element(),
            );
        }
        if show_advanced && want("continuous batching -cb") {
            speed.push(
                panel_row(
                    "Continuous batching",
                    "Lets slots share each step. Keep on when using more than one slot.",
                    switch_box(clean_switch_disableable(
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
                        scan_disabled,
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
                    div().w(px(150.)).child(clean_input_disableable(
                        &self.host_input,
                        window,
                        cx,
                        scan_disabled,
                    )),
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
            let port_invalid = self
                .port_input
                .read(cx)
                .value()
                .trim()
                .parse::<i32>()
                .ok()
                .is_none_or(|v| !(0..=65535).contains(&v));
            server.push(
                panel_row(
                    "Port",
                    "Port the server listens on. Each instance gets its own.",
                    div().w(px(104.)).child(clean_input_validated(
                        &self.port_input,
                        window,
                        cx,
                        scan_disabled,
                        port_invalid,
                    )),
                )
                .into_any_element(),
            );
            if port_invalid {
                server.push(
                    div()
                        .id("panel-port-error")
                        .role(Role::Alert)
                        .aria_label("Enter 0 (auto) or 1–65535.")
                        .test_support()
                        .w_full()
                        .px(px(8.))
                        .pb(px(4.))
                        .text_xs()
                        .text_color(negative_text())
                        .child("Enter 0 (auto) or 1–65535.")
                        .into_any_element(),
                );
            }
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
                    switch_box(clean_switch_disableable(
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
                        scan_disabled,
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
                    div().w(px(104.)).child(clean_input_disableable(
                        &self.threads_http_input,
                        window,
                        cx,
                        scan_disabled,
                    )),
                )
                .into_any_element(),
            );
        }
        if want("batch threads -tb") {
            server.push(
                panel_row(
                    "Batch threads",
                    "Threads used for prompt processing. 0 lets the backend decide.",
                    div().w(px(104.)).child(clean_input_disableable(
                        &self.threads_batch_input,
                        window,
                        cx,
                        scan_disabled,
                    )),
                )
                .into_any_element(),
            );
        }
        if want("router mode models path") {
            server.push(
                panel_row(
                    "Router mode",
                    "Serves every model in a folder from one server and loads them on demand.",
                    switch_box(clean_switch_disableable(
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
                        scan_disabled,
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
                            crate::ui::btn_disableable("panel-models-dir-settings", scan_disabled)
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
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.temp_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if want("top p --top-p") {
                sampling.push(
                    panel_row(
                        "Top P",
                        "Keeps the smallest set of tokens whose probability adds up to this value.",
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.top_p_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if want("top k --top-k") {
                sampling.push(
                    panel_row(
                        "Top K",
                        "Only the K most likely tokens are considered.",
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.top_k_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if want("min p --min-p") {
                sampling.push(
                    panel_row(
                        "Min P",
                        "Drops tokens below this share of the top token probability.",
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.min_p_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("typical p --typical") {
                sampling.push(
                    panel_row(
                        "Typical P",
                        "Prefers tokens that are as surprising as the average. 1 turns it off.",
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.typical_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("repeat penalty") {
                sampling.push(
                    panel_row(
                        "Repeat penalty",
                        "Values above 1 discourage repeating text.",
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.repeat_penalty_input,
                            window,
                            cx,
                            scan_disabled,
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
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.repeat_last_n_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("presence penalty") {
                sampling.push(
                    panel_row(
                        "Presence penalty",
                        "Penalizes tokens that already appeared.",
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.presence_penalty_input,
                            window,
                            cx,
                            scan_disabled,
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
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.frequency_penalty_input,
                            window,
                            cx,
                            scan_disabled,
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
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.seed_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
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
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(text_primary())
                                        .child("Max tokens"),
                                )
                                .child(div().w(px(104.)).child(clean_input_disableable(
                                    &self.max_predict_input,
                                    window,
                                    cx,
                                    scan_disabled,
                                ))),
                        )
                        .child(
                            h_flex().flex_wrap().gap(px(4.)).children(
                                max_pred_presets.into_iter().enumerate().map(
                                    |(i, (label, val))| {
                                        let active = current_max_pred == val;
                                        let value = val.to_string();
                                        preset_pill(
                                            ("panel-maxpill", i),
                                            label,
                                            active,
                                            scan_disabled,
                                            cx,
                                        )
                                        .role(Role::Button)
                                        .aria_label(label)
                                        .test_support()
                                        .on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                if this.models_loading {
                                                    return;
                                                }
                                                this.max_predict_input.update(cx, |state, cx| {
                                                    state.set_value(value.clone(), window, cx);
                                                });
                                                cx.notify();
                                            }),
                                        )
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
                        div().w(px(150.)).child(clean_select_disableable(
                            &self.reasoning_format_select,
                            true,
                            window,
                            cx,
                            scan_disabled,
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
                        div().w(px(150.)).child(clean_select_disableable(
                            &self.reasoning_effort_select,
                            true,
                            window,
                            cx,
                            scan_disabled,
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
                        switch_box(clean_switch_disableable(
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
                            scan_disabled,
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
                        div().w(px(150.)).child(clean_select_disableable(
                            &self.rope_scaling_select,
                            true,
                            window,
                            cx,
                            scan_disabled,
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
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.rope_scale_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if show_advanced && want("rope base frequency") {
                context_ext.push(
                    panel_row(
                        "RoPE base",
                        "Base frequency override.",
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.rope_freq_base_input,
                            window,
                            cx,
                            scan_disabled,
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
                        div().w(px(104.)).child(clean_input_disableable(
                            &self.main_gpu_input,
                            window,
                            cx,
                            scan_disabled,
                        )),
                    )
                    .into_any_element(),
                );
            }
            if want("split mode multi-gpu") {
                multi_gpu.push(
                    panel_row(
                        "Split mode",
                        "How the model is divided between GPUs.",
                        div().w(px(150.)).child(clean_select_disableable(
                            &self.split_mode_select,
                            true,
                            window,
                            cx,
                            scan_disabled,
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
                            .child(div().flex_1().min_w_0().child(clean_input_disableable(
                                &self.draft_model_input,
                                window,
                                cx,
                                scan_disabled,
                            )))
                            .child(
                                crate::ui::btn_disableable("panel-browse-draft", scan_disabled)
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
                                crate::ui::btn_disableable("panel-clear-draft", scan_disabled)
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
                let extra_refused = find_refused_extra_arg(&self.extra_args_input.read(cx).value());
                groups.push((
                    "Extra arguments",
                    vec![
                        v_flex()
                            .w_full()
                            .min_w_0()
                            .gap(px(4.))
                            .px(px(8.))
                            .py(px(5.))
                            .child(clean_textarea_validated(
                                &self.extra_args_input,
                                px(72.),
                                window,
                                cx,
                                scan_disabled,
                                extra_refused.is_some(),
                            ))
                            .child(div().text_xs().text_color(muted).child(
                                "Passed to llama-server as-is. Flags this app owns are refused.",
                            ))
                            .when_some(extra_refused, |col, flag| {
                                let msg = format!(
                                    "Flag {flag} is managed by this app and will be refused."
                                );
                                col.child(
                                    div()
                                        .id("panel-extra-args-error")
                                        .role(Role::Alert)
                                        .aria_label(msg.clone())
                                        .test_support()
                                        .text_xs()
                                        .text_color(negative_text())
                                        .child(msg),
                                )
                            })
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
            .child(model_action_bar)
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
                                    .child({
                                        let title =
                                            format!("{} / {}", model.filename, active_profile_name);
                                        let title_tooltip = title.clone();
                                        div()
                                            .id("models-panel-title")
                                            .role(Role::Heading)
                                            .aria_label(title.clone())
                                            .test_support()
                                            .min_w_0()
                                            .truncate()
                                            .text_sm()
                                            .font_semibold()
                                            .tooltip(move |window, cx| {
                                                build_hint_tooltip(
                                                    SharedString::from(title_tooltip.clone()),
                                                    window,
                                                    cx,
                                                )
                                            })
                                            .child(title)
                                    }),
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
                            .mt(px(8.))
                            .gap(px(8.))
                            .items_center()
                            .child(div().flex_1().min_w_0().child(clean_input_disableable(
                                &self.panel_search,
                                window,
                                cx,
                                scan_disabled,
                            )))
                            .child(
                                crate::ui::btn_disableable("panel-fit-vram", scan_disabled)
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
                                crate::ui::btn_disableable("panel-autodetect", scan_disabled)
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
                    .children(groups.into_iter().map(|(label, rows)| {
                        let collapsed =
                            query.trim().is_empty() && self.collapsed_panel_groups.contains(label);
                        panel_group(label, rows, collapsed, cx)
                    }))
                    .when(no_match, |scroll| {
                        scroll.child(
                            div()
                                .id("panel-no-match")
                                .role(Role::Label)
                                .aria_label("No settings match")
                                .test_support()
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
                                    .id("panel-dirty-indicator")
                                    .role(Role::Label)
                                    .aria_label(if dirty {
                                        "Unsaved changes"
                                    } else {
                                        "All changes saved"
                                    })
                                    .test_support()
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
                                    crate::ui::btn_disableable("panel-reload-model", scan_disabled)
                                        .small()
                                        .label("Reload model")
                                        .icon(LucideIcon::RefreshCw)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let running_id =
                                                this.selected_model_path().and_then(|path| {
                                                    this.supervisor
                                                        .instances()
                                                        .iter()
                                                        .find(|instance| {
                                                            instance.model_path == path
                                                        })
                                                        .map(|instance| instance.id)
                                                });
                                            if let Some(id) = running_id {
                                                let cfg = this.collect_server_config(cx);
                                                match crate::backend::server::Supervisor::preflight(
                                                    &cfg,
                                                    this.lan_start_pending,
                                                ) {
                                                    crate::backend::server::PreflightOutcome::Ready => {
                                                        this.stop_instance(id, window, cx);
                                                        this.start_instance(window, cx);
                                                    }
                                                    crate::backend::server::PreflightOutcome::Blocked {
                                                        title,
                                                        message,
                                                        log,
                                                        warning,
                                                    } => {
                                                        if let Some(line) = log {
                                                            this.push_log(line);
                                                        }
                                                        let kind = if warning {
                                                            crate::models::ToastKind::Warning
                                                        } else {
                                                            crate::models::ToastKind::Error
                                                        };
                                                        this.push_toast(
                                                            kind, title, message, window, cx,
                                                        );
                                                        cx.notify();
                                                    }
                                                    crate::backend::server::PreflightOutcome::LanConfirmationRequired {
                                                        message,
                                                    } => {
                                                        this.confirm_lan_start(message, window, cx);
                                                    }
                                                }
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
                                    .disabled(!dirty || scan_disabled)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reset_model_settings(window, cx);
                                    })),
                            )
                            .child(div().flex_1())
                            .child(
                                crate::ui::btn_disableable(
                                    "panel-profile-save-foot",
                                    scan_disabled,
                                )
                                .small()
                                .ghost()
                                .label("New profile")
                                .tooltip("Save the current form values as a new per-model profile")
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.open_create_profile_dialog(window, cx);
                                    },
                                )),
                            )
                            .child(
                                crate::ui::btn("panel-save")
                                    .small()
                                    .primary()
                                    .label("Save")
                                    .icon(LucideIcon::CircleCheck)
                                    .disabled(!dirty || scan_disabled)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.save_current_model_config(window, cx);
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn table_sort_head(
        &self,
        label: &'static str,
        col: usize,
        width: Option<Pixels>,
        target: SortTarget,
        cx: &Context<Self>,
    ) -> TableHead {
        let disabled = self.models_loading;
        let (sort_col, sort) = match target {
            SortTarget::Models => self
                .models_table
                .as_ref()
                .map(|delegate| (delegate.sort_col, delegate.sort))
                .unwrap_or((0, ColumnSort::Default)),
            SortTarget::Profiles => self
                .profiles_table
                .as_ref()
                .map(|delegate| (delegate.sort_col, delegate.sort))
                .unwrap_or((0, ColumnSort::Default)),
        };
        let indicator = if sort_col == col {
            match sort {
                ColumnSort::Ascending => Some(LucideIcon::ChevronUp),
                ColumnSort::Descending => Some(LucideIcon::ChevronDown),
                ColumnSort::Default => None,
            }
        } else {
            None
        };
        TableHead::new()
            .px(px(0.))
            .py(px(0.))
            .when(width.is_some(), |head| {
                head.w(width.unwrap()).min_w(width.unwrap())
            })
            .child(
                h_flex()
                    .id(match target {
                        SortTarget::Models => ("models-sort-head", col),
                        SortTarget::Profiles => ("profiles-sort-head", col),
                    })
                    .role(Role::Button)
                    .aria_label(format!("Sort by {label}"))
                    .test_support()
                    .w_full()
                    .h_full()
                    .px(px(8.))
                    .py(px(8.))
                    .items_center()
                    .gap(px(4.))
                    .when(!disabled, |head| head.cursor_pointer())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.models_loading {
                            return;
                        }
                        match target {
                            SortTarget::Models => {
                                if let Some(delegate) = &mut this.models_table {
                                    delegate.toggle_sort(col);
                                }
                            }
                            SortTarget::Profiles => {
                                if let Some(delegate) = &mut this.profiles_table {
                                    delegate.toggle_sort(col);
                                }
                            }
                        }
                        cx.notify();
                    }))
                    .child(div().text_xs().font_semibold().child(label))
                    .when_some(indicator, |this, icon| this.child(Icon::new(icon).xsmall())),
            )
    }
}

// ---------------------------------------------------------------------------
// Model catalog table
// ---------------------------------------------------------------------------

/// One row of the Models table. The row set is rebuilt by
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

pub struct TableDelegate<Row> {
    app: Option<WeakEntity<LlamaManagerApp>>,
    base: Vec<Row>,
    rows: Vec<Row>,
    sort_col: usize,
    sort: ColumnSort,
    compare: fn(usize, &Row, &Row) -> Ordering,
}

pub type ModelsTableDelegate = TableDelegate<ModelRow>;
pub type ProfilesTableDelegate = TableDelegate<ProfileRow>;

impl<Row> TableDelegate<Row>
where
    Row: Clone,
{
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn set_rows(&mut self, rows: Vec<Row>) {
        self.base = rows;
        self.rows = self.base.clone();
        self.apply_sort();
    }

    fn apply_sort(&mut self) {
        let mut rows = self.base.clone();
        let col = self.sort_col;
        let compare = self.compare;
        match self.sort {
            ColumnSort::Ascending => rows.sort_by(|a, b| compare(col, a, b)),
            ColumnSort::Descending => rows.sort_by(|a, b| compare(col, b, a)),
            ColumnSort::Default => {}
        }
        self.rows = rows;
    }

    pub fn toggle_sort(&mut self, col: usize) {
        if self.sort_col == col {
            self.sort = match self.sort {
                ColumnSort::Ascending => ColumnSort::Descending,
                ColumnSort::Descending => ColumnSort::Default,
                ColumnSort::Default => ColumnSort::Ascending,
            };
        } else {
            self.sort_col = col;
            self.sort = ColumnSort::Ascending;
        }
        self.apply_sort();
    }
}

impl TableDelegate<ModelRow> {
    pub fn new(app: WeakEntity<LlamaManagerApp>) -> Self {
        Self {
            app: Some(app),
            base: Vec::new(),
            rows: Vec::new(),
            sort_col: 0,
            sort: ColumnSort::Default,
            compare: compare_rows,
        }
    }
}

impl TableDelegate<ProfileRow> {
    pub fn new() -> Self {
        Self {
            app: None,
            base: Vec::new(),
            rows: Vec::new(),
            sort_col: 0,
            sort: ColumnSort::Default,
            compare: compare_profile_rows,
        }
    }
}

/// Row actions for the Models table: remove model.
fn models_actions_cell(
    weak: WeakEntity<LlamaManagerApp>,
    row: &ModelRow,
    row_ix: usize,
    disabled: bool,
    cx: &Context<LlamaManagerApp>,
) -> impl IntoElement {
    let delete_path = row.path.clone();
    let delete_name = row.filename.clone();
    let is_external = row.is_external;
    h_flex()
        .id(("model-row-actions", row_ix))
        .size_full()
        .px(px(8.))
        .py(px(2.))
        .items_center()
        .justify_end()
        .gap(px(2.))
        .on_hover(cx.listener({
            let path = row.path.clone();
            move |this, hovered, _, cx| {
                if *hovered {
                    this.hovered_model_cells.insert((path.clone(), 4));
                } else {
                    this.hovered_model_cells.remove(&(path.clone(), 4));
                }
                cx.notify();
            }
        }))
        .child(
            crate::ui::btn_disableable(("row-delete", row_ix), disabled)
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
}

fn profiles_actions_cell(
    row: &ProfileRow,
    row_ix: usize,
    disabled: bool,
    cx: &Context<LlamaManagerApp>,
) -> impl IntoElement {
    let rename_id = row.id.clone();
    let delete_id = row.id.clone();
    let delete_name = row.name.clone();
    let hover_key = format!("profile:{}", row.id);
    h_flex()
        .id(("profile-actions", row_ix))
        .size_full()
        .px(px(8.))
        .py(px(2.))
        .items_center()
        .justify_end()
        .gap(px(2.))
        .on_hover(cx.listener({
            let key = hover_key.clone();
            move |this, hovered, _, cx| {
                if *hovered {
                    this.hovered_model_cells.insert((key.clone(), 4));
                } else {
                    this.hovered_model_cells.remove(&(key.clone(), 4));
                }
                cx.notify();
            }
        }))
        .when(!row.is_default, |flex| {
            flex.child(
                Button::new(("profile-rename", row_ix))
                    .xsmall()
                    .ghost()
                    .cursor_pointer()
                    .disabled(disabled)
                    .icon(LucideIcon::Pencil)
                    .tooltip("Rename profile")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.models_loading {
                            return;
                        }
                        this.open_rename_profile_dialog(&rename_id, window, cx);
                    })),
            )
            .child(
                Button::new(("profile-delete", row_ix))
                    .xsmall()
                    .ghost()
                    .cursor_pointer()
                    .disabled(disabled)
                    .icon(LucideIcon::Trash)
                    .tooltip("Delete profile")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.models_loading {
                            return;
                        }
                        this.confirm_delete_model_profile(&delete_id, &delete_name, window, cx);
                    })),
            )
        })
}

#[derive(Clone, PartialEq)]
pub struct ProfileRow {
    pub id: String,
    pub name: String,
    pub port: String,
    pub context: String,
    pub gpu: String,
    pub is_default: bool,
    pub is_active: bool,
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
        fit_context_step(current, free, |step| {
            let mut cfg = self.collect_server_config(cx);
            cfg.context_size = step;
            estimate_memory(
                self.launcher_model_size,
                self.launcher_model_params.as_ref(),
                &cfg,
            )
            .total
        })
    }

    /// Rebuild the Models table rows from the catalog, the current search text
    /// and the live run status. Safe to call every poll tick: the table only
    /// refreshes when the visible rows actually change.
    pub fn sync_models_table(&mut self, cx: &mut Context<Self>) {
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

        self.hovered_model_cells
            .retain(|(p, _)| p.starts_with("profile:") || rows.iter().any(|r| &r.path == p));
        if let Some(delegate) = &mut self.models_table
            && delegate.rows() != rows.as_slice()
        {
            delegate.set_rows(rows);
            cx.notify();
        }
    }

    pub fn sync_profiles_table(&mut self, cx: &mut Context<Self>) {
        let profile_ids: Vec<String> = self
            .model_profiles()
            .map(|set| set.profiles.iter().map(|p| p.id.clone()).collect())
            .unwrap_or_default();
        self.hovered_model_cells
            .retain(|(key, _)| match key.strip_prefix("profile:") {
                Some(id) => profile_ids.iter().any(|p| p == id),
                None => true,
            });
        let query = self.profiles_search.read(cx).value().trim().to_lowercase();
        let rows: Vec<ProfileRow> = match (self.selected_model(), self.model_profiles()) {
            (Some(_), Some(set)) => set
                .profiles
                .iter()
                .filter(|p| query.is_empty() || p.name.to_lowercase().contains(&query))
                .map(|p| {
                    let cfg = &p.config;
                    ProfileRow {
                        id: p.id.clone(),
                        name: p.name.clone(),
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
                        gpu: if cfg.execution_mode == "cpu" || cfg.gpu_layers <= 0 {
                            "CPU only".to_string()
                        } else if cfg.execution_mode == "gpu"
                            && cfg.gpu_layers >= crate::backend::server::GPU_LAYERS_ALL_THRESHOLD
                        {
                            "Auto".to_string()
                        } else {
                            format!("Manual · {}", cfg.gpu_layers.max(0))
                        },
                        is_default: p.is_default,
                        is_active: p.id == set.active_id,
                    }
                })
                .collect(),
            _ => Vec::new(),
        };

        if let Some(delegate) = &mut self.profiles_table
            && delegate.rows() != rows.as_slice()
        {
            delegate.set_rows(rows);
        }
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

/// Which delegate a sortable table header toggles.
#[derive(Clone, Copy)]
enum SortTarget {
    Models,
    Profiles,
}

fn meter(fraction: f32, color: gpui_kit::Hsla, over: bool) -> gpui_kit::Div {
    div()
        .w_full()
        .h(px(6.))
        .rounded(RADIUS_BAR_TRACK)
        .bg(raised())
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(fraction.clamp(0.0, 1.0)))
                .rounded(RADIUS_BAR_TRACK)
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
        .rounded(RADIUS_BAR_TRACK)
        .bg(raised())
        .overflow_hidden()
        .when(over, |bar| bar.border_1().border_color(warning()))
        .children(segments.iter().enumerate().map(|(index, (size, color))| {
            let last = segments.len().saturating_sub(1);
            div()
                .h_full()
                .min_w_0()
                .w(relative((*size as f32 / capacity as f32).clamp(0.0, 1.0)))
                .when(index == 0, |el| el.rounded_l_full())
                .when(index == last, |el| el.rounded_r_full())
                .bg(*color)
        }))
        .when(total == 0, |bar| bar.child(div().flex_1()))
}

fn switch_box(switch: impl IntoElement) -> gpui_kit::Div {
    div().flex_shrink_0().child(switch)
}

/// Build a settings hint tooltip whose text wraps inside a fixed-width
/// frame. Plain `Tooltip::new` text is measured as one long line: the
/// tooltip's internal flex row keeps the text item at its one-line width
/// past any max-width (see gpui-kit "Wrap Long Content"), so the content
/// carries a definite width instead. The native tooltip anchors to the
/// mouse position; a negative left margin on the tooltip root shifts
/// the whole framed popup back so it sits under the info icon. (Neither
/// a relative offset nor a negative margin on the content works: the
/// first drops the item out of the flex parent's size computation and
/// the popup background collapses, the second only pushes the text out
/// of the background box.)
fn build_hint_tooltip(hint: SharedString, window: &mut Window, cx: &mut App) -> AnyView {
    Tooltip::element(move |_, _| div().w(px(228.)).child(hint.clone()))
        .ml(px(-20.))
        .max_w(px(260.))
        .build(window, cx)
}

/// One settings row: label plus an info tooltip on the left, the control on
/// the right. Mirrors the demo panel instead of the old card-in-card sections.
/// The info icon stays hidden until the row is hovered (GPUI group hover),
/// matching the demo; its tooltip shows on hovering the icon itself. Every
/// row keeps the field-row height so switch-only rows render with the same
/// rhythm as rows holding an input, button, or select.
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
        .min_h(px(44.))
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
                        .text_color(text_primary())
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

fn panel_group(
    label: &'static str,
    rows: Vec<AnyElement>,
    collapsed: bool,
    cx: &mut Context<LlamaManagerApp>,
) -> gpui_kit::Div {
    let muted = cx.theme().muted_foreground;
    let chevron = if collapsed {
        LucideIcon::ChevronRight
    } else {
        LucideIcon::ChevronDown
    };
    let count = rows.len();
    v_flex()
        .w_full()
        .min_w_0()
        .pt(px(8.))
        .child(
            h_flex()
                .id(format!("panel-group:{label}"))
                .role(Role::Button)
                .aria_label(format!("{label} ({count})"))
                .aria_expanded(!collapsed)
                .test_support()
                .w_full()
                .px(px(8.))
                .py(px(5.))
                .gap(px(6.))
                .items_center()
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|style| style.bg(raised()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.collapsed_panel_groups.remove(label) {
                        this.collapsed_panel_groups.insert(label);
                    }
                    cx.notify();
                }))
                .child(Icon::new(chevron).xsmall().text_color(muted.opacity(0.75)))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(muted.opacity(0.85))
                        .child(label),
                )
                .when(collapsed, |row| {
                    row.child(
                        div()
                            .text_xs()
                            .font_family("Consolas")
                            .text_color(muted.opacity(0.55))
                            .child(format!("{count}")),
                    )
                }),
        )
        .when(!collapsed, |group| group.children(rows))
}

fn find_refused_extra_arg(raw: &str) -> Option<&'static str> {
    const OWNED: [&str; 10] = [
        "-m",
        "--model",
        "--host",
        "--port",
        "-c",
        "--ctx-size",
        "-ngl",
        "--gpu-layers",
        "--n-gpu-layers",
        "--metrics",
    ];
    for token in raw.split_whitespace() {
        let flag = token.split('=').next().unwrap_or(token);
        if let Some(matched) = OWNED.iter().copied().find(|owned| *owned == flag) {
            return Some(matched);
        }
    }
    None
}

fn preset_pill(
    id: (&'static str, usize),
    label: &'static str,
    active: bool,
    disabled: bool,
    cx: &gpui_kit::App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let sky = primary();
    let muted = cx.theme().muted_foreground;
    div()
        .id(id)
        .px(px(8.))
        .py(px(3.))
        .rounded(RADIUS_FIELD)
        .when(!disabled, |pill| pill.cursor_pointer())
        .when(disabled, |pill| pill.opacity(0.5))
        .focus_visible(|style| {
            style
                .border_1()
                .border_color(crate::ui::theme::focus_ring())
        })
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

#[cfg(test)]
mod tests {
    use super::fit_context_step;

    #[test]
    fn fit_context_step_is_idempotent_once_current_fits() {
        let total_for = |ctx: i32| Some(ctx as u64);
        assert_eq!(fit_context_step(16384, 4096, total_for), Some(4096));
        assert_eq!(fit_context_step(4096, 4096, total_for), None);
        assert_eq!(fit_context_step(2048, 4096, total_for), None);
    }

    #[test]
    fn fit_context_step_falls_back_to_minimum_when_nothing_fits() {
        let total_for = |ctx: i32| Some(ctx as u64 + 10_000);
        assert_eq!(fit_context_step(8192, 4096, total_for), Some(128));
        assert_eq!(fit_context_step(128, 4096, total_for), None);
    }
}
