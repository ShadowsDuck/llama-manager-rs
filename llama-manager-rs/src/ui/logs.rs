use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogAction, DialogClose, DialogFooter};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{ActiveTheme, Sizable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, FontWeight, HighlightStyle, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, StyledText,
    Window, div, px,
};

use crate::LlamaManagerApp;
use crate::backend::log_store::{LogLine, LogQuery, LogSegment, find_ranges, source_label};
use crate::models::{Tab, ToastKind};
use crate::ui::theme;

impl LlamaManagerApp {
    pub fn render_logs(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let at_bottom = self.logs_scroll.offset().y + self.logs_scroll.max_offset().y >= px(-1.);
        if at_bottom {
            self.logs_pinned = true;
        }
        if self.logs_pinned {
            self.logs_scroll.scroll_to_bottom();
        }

        let theme = cx.theme().clone();
        let search_text = self.log_search.read(cx).value().to_string();
        let needle = {
            let trimmed = search_text.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        };
        let (lines, total, app_count, server_count, multi_instance) = match self.log_store.lock() {
            Ok(store) => {
                let query = LogQuery {
                    segment: self.log_segment,
                    level: self.log_level_filter,
                    search: Some(search_text.as_str()),
                };
                let (total, app_count, server_count) = store.counts();
                (
                    store.query(&query),
                    total,
                    app_count,
                    server_count,
                    store.distinct_server_instances() > 1,
                )
            }
            Err(_) => (Vec::new(), 0, 0, 0, false),
        };
        let shown = lines.len();
        let export_text = lines
            .iter()
            .map(|line| line.raw.clone())
            .collect::<Vec<_>>()
            .join("\n");
        let segment = self.log_segment;
        let clear_disabled = match segment {
            LogSegment::All => total == 0,
            LogSegment::App => app_count == 0,
            LogSegment::Server => server_count == 0,
        };

        let segment_button = |id: &'static str, label: String, active: bool, target: LogSegment| {
            let button = crate::ui::btn(id).xsmall().label(label);
            let button = if active {
                button.primary()
            } else {
                button.ghost()
            };
            button.on_click(cx.listener(move |this, _, _, cx| {
                this.log_segment = target;
                cx.notify();
            }))
        };

        let toolbar = h_flex()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(segment_button(
                        "logs-seg-all",
                        format!("All ({total})"),
                        segment == LogSegment::All,
                        LogSegment::All,
                    ))
                    .child(segment_button(
                        "logs-seg-app",
                        format!("App ({app_count})"),
                        segment == LogSegment::App,
                        LogSegment::App,
                    ))
                    .child(segment_button(
                        "logs-seg-server",
                        format!("Server ({server_count})"),
                        segment == LogSegment::Server,
                        LogSegment::Server,
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(180.))
                    .child(crate::ui::clean_input(&self.log_search, window, cx)),
            )
            .child(
                div()
                    .w(px(190.))
                    .flex_none()
                    .child(crate::ui::clean_select(&self.log_level_select, false, window, cx)),
            )
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(
                        crate::ui::btn_disableable("logs-copy", shown == 0)
                            .xsmall()
                            .label("Copy")
                            .icon(LucideIcon::Copy)
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                    export_text.clone(),
                                ));
                            })),
                    )
                    .child(
                        crate::ui::btn_disableable("logs-save", shown == 0)
                            .xsmall()
                            .label("Save")
                            .icon(LucideIcon::Download)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let search = this.log_search.read(cx).value().to_string();
                                let text = this
                                    .log_store
                                    .lock()
                                    .map(|store| {
                                        store.export_text(&LogQuery {
                                            segment: this.log_segment,
                                            level: this.log_level_filter,
                                            search: Some(search.as_str()),
                                        })
                                    })
                                    .unwrap_or_default();
                                cx.spawn_in(window, async move |this, cx| {
                                    let result = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let path = rfd::FileDialog::new()
                                                .set_title("Save logs")
                                                .set_file_name("llama-manager-logs.log")
                                                .add_filter("Log files", &["log"])
                                                .save_file();
                                            match path {
                                                Some(path) => std::fs::write(&path, text)
                                                    .map_err(|error| error.to_string()),
                                                None => Err("cancelled".to_string()),
                                            }
                                        })
                                        .await;
                                    let _ = this.update_in(cx, |app, window, cx| {
                                        match &result {
                                            Ok(()) => app.push_toast(
                                                ToastKind::Success,
                                                "Logs Saved",
                                                "Filtered log lines saved.",
                                                window,
                                                cx,
                                            ),
                                            Err(error) if error == "cancelled" => {}
                                            Err(error) => app.push_toast(
                                                ToastKind::Error,
                                                "Save Logs Failed",
                                                error.clone(),
                                                window,
                                                cx,
                                            ),
                                        }
                                        cx.notify();
                                    });
                                })
                                .detach();
                            })),
                    )
                    .child(
                        crate::ui::btn_disableable("logs-clear", clear_disabled)
                            .xsmall()
                            .label("Clear")
                            .icon(LucideIcon::Trash)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if matches!(this.log_segment, LogSegment::Server) {
                                    let weak = cx.weak_entity();
                                    let margin_top = px(
                                        ((window.viewport_size().height.as_f32() - 160.) / 2.)
                                            .max(16.),
                                    );
                                    window.open_alert_dialog(cx, move |alert, _, _| {
                                        alert
                                            .margin_top(margin_top)
                                            .title("Clear server logs")
                                            .description(
                                                "Clear log lines from every server instance? This cannot be undone.",
                                            )
                                            .footer(
                                                DialogFooter::new()
                                                    .child(
                                                        DialogClose::new().trigger(|button| {
                                                            button
                                                                .cursor_pointer()
                                                                .label("Cancel")
                                                        }),
                                                    )
                                                    .child(
                                                        DialogAction::new().child(
                                                            Button::new(
                                                                "logs-clear-server-confirm",
                                                            )
                                                            .label("Clear")
                                                            .cursor_pointer()
                                                            .with_variant(
                                                                ButtonVariant::Danger,
                                                            ),
                                                        ),
                                                    ),
                                            )
                                            .on_ok({ let weak = weak.clone(); move |_, _, cx| {
                                                if let Some(entity) = weak.upgrade() {
                                                    entity.update(cx, |this, cx| {
                                                        if let Ok(mut store) =
                                                            this.log_store.lock()
                                                        {
                                                            store.clear(LogSegment::Server);
                                                        }
                                                        cx.notify();
                                                    });
                                                }
                                                true
                                            } })
                                    });
                                } else {
                                    let scope = this.log_segment;
                                    if let Ok(mut store) = this.log_store.lock() {
                                        store.clear(scope);
                                    }
                                    cx.notify();
                                }
                            })),
                    ),
            );

        let body: AnyElement = if lines.is_empty() {
            let (message, show_overview_cta) = if segment == LogSegment::Server && server_count == 0
            {
                (
                    "No server output yet. Start a server on the Overview page to see its output here.",
                    true,
                )
            } else if segment == LogSegment::App && app_count == 0 {
                ("No application messages yet.", false)
            } else {
                ("No lines match the current filters.", false)
            };
            v_flex()
                .flex_1()
                .w_full()
                .min_h_0()
                .items_center()
                .justify_center()
                .gap(px(12.))
                .p(px(14.))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(message),
                )
                .when(show_overview_cta, |this| {
                    this.child(
                        crate::ui::btn("logs-go-overview")
                            .xsmall()
                            .primary()
                            .label("Go to Overview")
                            .icon(LucideIcon::ArrowRight)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab = Tab::Overview;
                                cx.notify();
                            })),
                    )
                })
                .into_any_element()
        } else {
            let highlight_bg = theme.warning.opacity(0.35);
            let rows: Vec<AnyElement> = lines
                .iter()
                .map(|line| {
                    log_row(line, multi_instance, needle.as_deref(), highlight_bg)
                        .into_any_element()
                })
                .collect();
            div()
                .relative()
                .flex_1()
                .w_full()
                .min_h_0()
                .child(
                    v_flex()
                        .id("console-logs-scroll")
                        .flex_1()
                        .w_full()
                        .min_h_0()
                        .p(px(14.))
                        .gap(px(4.))
                        .overflow_y_scroll()
                        .track_scroll(&self.logs_scroll.clone())
                        .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.notify()))
                        .font_family("Consolas")
                        .text_xs()
                        .children(rows),
                )
                .child(Scrollbar::vertical(&self.logs_scroll.clone()))
                .when(!self.logs_pinned, |this| {
                    this.child(
                        div().absolute().right(px(16.)).bottom(px(16.)).child(
                            crate::ui::btn("logs-jump-latest")
                                .xsmall()
                                .primary()
                                .label("Jump to latest")
                                .icon(LucideIcon::ArrowDown)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.logs_pinned = true;
                                    this.logs_scroll.scroll_to_bottom();
                                    cx.notify();
                                })),
                        ),
                    )
                })
                .into_any_element()
        };

        v_flex()
            .w_full()
            .h_full()
            .gap(px(12.))
            .child(
                div()
                    .w_full()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.secondary.opacity(0.5))
                    .overflow_hidden()
                    .child(div().px(px(14.)).py(px(10.)).child(toolbar)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .overflow_hidden()
                    .child(body),
            )
            .child(
                div()
                    .w_full()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!("Showing {shown} of {total} lines")),
            )
    }
}

fn log_row(
    line: &LogLine,
    multi_instance: bool,
    needle: Option<&str>,
    highlight_bg: gpui_kit::Hsla,
) -> gpui_kit::Div {
    let chip = match line.level {
        crate::backend::log_store::LogLevel::Warn => Some(("WARN", theme::warning())),
        crate::backend::log_store::LogLevel::Error => Some(("ERROR", theme::negative())),
        _ => None,
    };
    h_flex()
        .w_full()
        .min_w_0()
        .gap(px(10.))
        .items_start()
        .child(
            div()
                .flex_none()
                .w(px(58.))
                .text_color(theme::text_muted())
                .child(line.time_label.clone()),
        )
        .child(
            div()
                .flex_none()
                .w(px(176.))
                .truncate()
                .text_color(theme::text_secondary())
                .child(source_label(line, multi_instance)),
        )
        .when_some(chip, |this, (label, color)| {
            this.child(
                div()
                    .flex_none()
                    .w(px(44.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(color.opacity(0.4))
                    .bg(color.opacity(0.15))
                    .px(px(4.))
                    .py(px(1.))
                    .text_center()
                    .font_semibold()
                    .text_color(color)
                    .child(label),
            )
        })
        .when_some(line.category.as_ref(), |this, category| {
            this.child(
                div()
                    .flex_none()
                    .max_w(px(220.))
                    .truncate()
                    .text_color(theme::text_muted())
                    .child(styled_text(category, needle, highlight_bg)),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(theme::text_primary())
                .child(styled_text(&line.message, needle, highlight_bg)),
        )
}

fn styled_text(text: &str, needle: Option<&str>, highlight_bg: gpui_kit::Hsla) -> AnyElement {
    let styled = StyledText::new(SharedString::from(text.to_string()));
    let ranges = needle.map_or_else(Vec::new, |text_needle| find_ranges(text, text_needle));
    if ranges.is_empty() {
        styled.into_any_element()
    } else {
        styled
            .with_highlights(ranges.into_iter().map(|range| {
                (
                    range,
                    HighlightStyle {
                        background_color: Some(highlight_bg),
                        font_weight: Some(FontWeight::BOLD),
                        ..HighlightStyle::default()
                    },
                )
            }))
            .into_any_element()
    }
}
