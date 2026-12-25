use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, h_flex,
    scroll::ScrollableElement as _,
    table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
    v_flex,
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::ui::theme::{
    RADIUS_CARD, RADIUS_FIELD, RADIUS_SURFACE, bg_card, border_subtle, raised, step, text_primary,
};
use crate::ui::{clean_input_disableable, success_badge};

use super::table::{SortTarget, mono_cell, profiles_actions_cell};

impl LlamaManagerApp {
    pub(super) fn render_profiles_card(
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
}
