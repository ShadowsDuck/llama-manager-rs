use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, Sizable as _, h_flex,
    scroll::ScrollableElement as _,
    spinner::Spinner,
    table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
    v_flex,
};
use gpui_kit::{
    Context, ExternalPaths, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::models::ToastKind;
use crate::ui::theme::{
    RADIUS_CARD, RADIUS_FIELD, RADIUS_SURFACE, accent, bg_card, border_subtle, raised, step,
    text_muted, text_primary, text_secondary,
};
use crate::ui::{accent_badge, clean_input_disableable};

mod panel;
mod profiles;
mod table;

pub use panel::CTX_STEPS;
pub use table::{ModelsTableDelegate, ProfilesTableDelegate};

use panel::build_hint_tooltip;
use table::{SortTarget, models_actions_cell, mono_cell};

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
                                    h_flex()
                                        .gap(px(6.))
                                        .items_center()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(Spinner::new().xsmall().color(muted))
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
                    .when(self.models_loading, |el| {
                        el.child(
                            h_flex()
                                .gap(px(6.))
                                .items_center()
                                .child(Spinner::new().xsmall().color(muted))
                                .child(empty_message),
                        )
                    })
                    .when(!self.models_loading, |el| el.child(empty_message))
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
                    .when(self.models_loading, |el| {
                        el.child(
                            h_flex()
                                .gap(px(6.))
                                .items_center()
                                .child(Spinner::new().xsmall().color(muted))
                                .child(empty_message),
                        )
                    })
                    .when(!self.models_loading, |el| el.child(empty_message))
                    .into_any_element(),
            })
    }
}
