use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::{Context, IntoElement, ParentElement as _, SharedString, Styled as _, div, px};

use crate::LlamaManagerApp;
use crate::backend::log_parse;
use crate::ui::theme;

impl LlamaManagerApp {
    pub(super) fn render_recent_logs(&mut self, cx: &mut Context<Self>) -> gpui_kit::Div {
        let selected = self.selected();
        let has_selected = selected.is_some();
        let name = selected
            .map(|server| server.short_name.clone())
            .unwrap_or_default();
        let lines: Vec<SharedString> = selected
            .and_then(|server| {
                self.log_store.lock().ok().map(|store| {
                    store
                        .raw_lines(server.id)
                        .iter()
                        .rev()
                        .take(5)
                        .rev()
                        .map(|line| SharedString::from(log_parse::strip_ansi(line)))
                        .collect::<Vec<_>>()
                })
            })
            .unwrap_or_default();
        let muted = theme::text_muted();
        let empty_log_msg = if has_selected {
            "Waiting for server output…"
        } else {
            "No server instance running"
        };

        v_flex()
            .w_full()
            .gap(px(10.))
            .pt(px(14.))
            .pb(px(12.))
            .border_t_1()
            .border_color(theme::border_subtle())
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(div().text_sm().font_medium().child(if name.is_empty() {
                        "Recent logs".to_string()
                    } else {
                        format!("Recent logs · {name}")
                    }))
                    .child(
                        crate::ui::btn("open-console")
                            .xsmall()
                            .label("Open console")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab = crate::models::Tab::Logs;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap(px(2.))
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(muted)
                    .children(if lines.is_empty() {
                        vec![div().child(empty_log_msg).into_any_element()]
                    } else {
                        lines
                            .into_iter()
                            .map(|line| {
                                let lower = line.to_ascii_lowercase();
                                let line_color = if lower.contains(" error")
                                    || lower.contains(" e ")
                                    || lower.starts_with("error")
                                {
                                    theme::negative_text()
                                } else if lower.contains(" warn")
                                    || lower.contains(" w ")
                                    || lower.starts_with("warn")
                                {
                                    theme::warning()
                                } else {
                                    muted
                                };
                                div()
                                    .truncate()
                                    .text_color(line_color)
                                    .child(line)
                                    .into_any_element()
                            })
                            .collect()
                    }),
            )
    }
}
