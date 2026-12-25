use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{InteractiveElementExt as _, StyledExt as _, TestSupportExt as _, spring};
use gpui_kit::component::button::{ButtonVariant, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogAction, DialogClose, DialogEntrance, DialogFooter};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, FontWeight, HighlightStyle, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    StyledText, Window, canvas, div, px,
};

use crate::LlamaManagerApp;
use crate::backend::log_store::{
    InstanceSnapshot, LogLine, LogQuery, LogSegment, LogViewSnapshot, find_ranges,
    instance_option_labels, source_label,
};
use crate::models::{Tab, ToastKind};
use crate::ui::theme;

impl LlamaManagerApp {
    fn current_log_export(&self, cx: &mut Context<Self>) -> String {
        let search = self.log_search.read(cx).value().to_string();
        self.log_store
            .lock()
            .map(|store| {
                store.export_text(&LogQuery {
                    segment: self.log_segment,
                    level: self.log_level_filter,
                    search: Some(search.as_str()),
                    instance_id: self.log_instance_filter,
                })
            })
            .unwrap_or_default()
    }

    pub fn render_logs(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let at_bottom = self.logs_scroll.offset().y + self.logs_scroll.max_offset().y <= px(1.);
        self.logs_pinned = at_bottom;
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
        let snapshot: LogViewSnapshot = match self.log_store.lock() {
            Ok(store) => {
                let query = LogQuery {
                    segment: self.log_segment,
                    level: self.log_level_filter,
                    search: Some(search_text.as_str()),
                    instance_id: self.log_instance_filter,
                };
                store.view_snapshot(&query)
            }
            Err(_) => LogViewSnapshot::default(),
        };
        let reset_selection = self.log_instance_filter != snapshot.effective_instance_id;
        self.log_instance_filter = snapshot.effective_instance_id;
        let running_ids: Vec<u64> = self.supervisor.instances().iter().map(|i| i.id).collect();
        let next_options: Vec<(Option<u64>, SharedString)> =
            instance_option_labels(&snapshot.instances, &running_ids)
                .into_iter()
                .map(|(id, label)| (id, label.into()))
                .collect();
        let desired_row = self
            .log_instance_filter
            .and_then(|id| {
                next_options
                    .iter()
                    .position(|(opt_id, _)| *opt_id == Some(id))
            })
            .unwrap_or(0);
        if self.log_instance_options != next_options {
            let labels: Vec<SharedString> = next_options
                .iter()
                .map(|(_, label)| label.clone())
                .collect();
            self.log_instance_options = next_options;
            self.log_instance_select.update(cx, |sel, cx| {
                sel.set_items(
                    gpui_kit::component::select::SearchableVec::new(labels),
                    window,
                    cx,
                );
                sel.set_selected_index(
                    Some(gpui_kit::component::IndexPath::default().row(desired_row)),
                    window,
                    cx,
                );
            });
        } else if reset_selection {
            self.log_instance_select.update(cx, |sel, cx| {
                sel.set_selected_index(Some(gpui_kit::component::IndexPath::default()), window, cx);
            });
        }
        let (lines, total, app_count, server_count, clear_disabled) = (
            snapshot.lines,
            snapshot.counts.total,
            snapshot.counts.app,
            snapshot.counts.server,
            !snapshot.clear_enabled,
        );
        let has_instances = !snapshot.instances.is_empty();
        let shown = lines.len();
        let segment = self.log_segment;
        let instance_disabled = !has_instances || segment == LogSegment::App;

        let seg_state_entity = window.use_keyed_state("logs-seg-widths", cx, |_, _| {
            std::rc::Rc::new(std::cell::Cell::new(([0.0_f32; 3], false)))
        });
        let seg_state_cell = seg_state_entity.read(cx).clone();
        let (seg_widths, seg_animate) = seg_state_cell.get();
        let has_measured = seg_widths.iter().all(|&w| w > 0.0);
        let active_idx = match segment {
            LogSegment::All => 0,
            LogSegment::App => 1,
            LogSegment::Server => 2,
        };
        let target_x: f32 = seg_widths[..active_idx].iter().sum();
        let target_w: f32 = seg_widths[active_idx];
        let seg_motion = cx
            .theme()
            .motion_tokens()
            .spring_move
            .with_travel(has_measured && seg_animate);
        let pill_x = spring("logs-seg-pill-x", px(target_x), seg_motion, window, cx);
        let pill_w = spring("logs-seg-pill-w", px(target_w), seg_motion, window, cx);
        if seg_animate
            && has_measured
            && (pill_x - px(target_x)).abs() < px(0.5)
            && (pill_w - px(target_w)).abs() < px(0.5)
        {
            seg_state_cell.set((seg_widths, false));
        }

        let segment_button = |index: usize,
                              id: &'static str,
                              label: &'static str,
                              count: usize,
                              active: bool,
                              target: LogSegment| {
            let click_state_cell = seg_state_cell.clone();
            let canvas_state_cell = seg_state_cell.clone();
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(format!("{label} {count}"))
                .test_support()
                .relative()
                .h(px(28.))
                .px(px(12.))
                .rounded(theme::RADIUS_FIELD)
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .focus_visible(|style| {
                    style
                        .border_1()
                        .border_color(theme::focus_ring())
                        .shadow(vec![gpui_kit::BoxShadow {
                            color: theme::focus_ring_glow(),
                            offset: gpui_kit::point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(1.5),
                            inset: false,
                        }])
                })
                .when(active && !has_measured, |this| this.bg(theme::step()))
                .when(active, |this| this.text_color(theme::text_primary()))
                .when(!active, |this| {
                    this.text_color(theme::text_secondary())
                        .hover(|style| style.text_color(theme::text_primary()))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.log_segment != target {
                        let (widths, _) = click_state_cell.get();
                        click_state_cell.set((widths, true));
                        this.log_segment = target;
                        cx.notify();
                    }
                }))
                .child(
                    canvas(
                        move |bounds, _, _| {
                            let (mut widths, animate) = canvas_state_cell.get();
                            widths[index] = bounds.size.width.as_f32();
                            canvas_state_cell.set((widths, animate));
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(div().text_xs().font_medium().child(label))
                .child(
                    div()
                        .font_family("Consolas")
                        .text_xs()
                        .text_color(theme::text_muted())
                        .child(count.to_string()),
                )
        };

        let toolbar = v_flex()
            .w_full()
            .gap(px(8.))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .relative()
                            .bg(theme::bg_segment())
                            .border_1()
                            .border_color(theme::border_input())
                            .rounded(theme::RADIUS_CARD)
                            .p(px(2.))
                            .when(has_measured, |this| {
                                this.child(
                                    div()
                                        .absolute()
                                        .top(px(2.))
                                        .bottom(px(2.))
                                        .left(px(2.) + pill_x)
                                        .w(pill_w)
                                        .rounded(theme::RADIUS_FIELD)
                                        .bg(theme::step()),
                                )
                            })
                            .child(segment_button(
                                0,
                                "logs-seg-all",
                                "All",
                                total,
                                segment == LogSegment::All,
                                LogSegment::All,
                            ))
                            .child(segment_button(
                                1,
                                "logs-seg-app",
                                "App",
                                app_count,
                                segment == LogSegment::App,
                                LogSegment::App,
                            ))
                            .child(segment_button(
                                2,
                                "logs-seg-server",
                                "Server",
                                server_count,
                                segment == LogSegment::Server,
                                LogSegment::Server,
                            )),
                    )
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .child(
                                crate::ui::btn_disableable("logs-copy", shown == 0)
                                    .xsmall()
                                    .label("Copy")
                                    .icon(LucideIcon::Copy)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let text = this.current_log_export(cx);
                                        let line_count = text.lines().count();
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            text,
                                        ));
                                        this.push_toast(
                                            ToastKind::Info,
                                            "Logs copied",
                                            format!("{line_count} lines copied to clipboard."),
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                crate::ui::btn_disableable("logs-save", shown == 0)
                                    .xsmall()
                                    .label("Save")
                                    .icon(LucideIcon::Download)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let text = this.current_log_export(cx);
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
                                        let scope = this.log_segment;
                                        let instance_id = this.log_instance_filter;
                                        let (title, description) = match (scope, instance_id) {
                                            (LogSegment::All, _) => (
                                                "Clear all logs",
                                                "Clear all app and server log lines? This cannot be undone.",
                                            ),
                                            (LogSegment::App, _) => (
                                                "Clear app logs",
                                                "Clear all application log lines? This cannot be undone.",
                                            ),
                                            (LogSegment::Server, None) => (
                                                "Clear server logs",
                                                "Clear log lines from every server instance? This cannot be undone.",
                                            ),
                                            (LogSegment::Server, Some(_)) => (
                                                "Clear instance logs",
                                                "Clear log lines for the selected server instance? This cannot be undone.",
                                            ),
                                        };
                                        let weak = cx.weak_entity();
                                        let margin_top = px(
                                            ((window.viewport_size().height.as_f32() - 160.) / 2.)
                                                .max(16.),
                                        );
                                        window.open_alert_dialog(cx, move |alert, _, _| {
                                            alert
                                                .entrance(DialogEntrance::FadeSlide)
                                                .margin_top(margin_top)
                                                .title(title)
                                                .description(description)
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
                                                                crate::ui::btn(
                                                                    "logs-clear-server-confirm",
                                                                )
                                                                .label("Clear")
                                                                .with_variant(
                                                                    ButtonVariant::Danger,
                                                                ),
                                                            ),
                                                        ),
                                                )
                                                .on_ok({
                                                    let weak = weak.clone();
                                                    move |_, _, cx| {
                                                        if let Some(entity) = weak.upgrade() {
                                                            entity.update(cx, |this, cx| {
                                                                if let Ok(mut store) =
                                                                    this.log_store.lock()
                                                                {
                                                                    store.clear_scoped(
                                                                        scope,
                                                                        instance_id,
                                                                    );
                                                                }
                                                                if scope != LogSegment::App {
                                                                    this.log_instance_filter = None;
                                                                }
                                                                cx.notify();
                                                            });
                                                        }
                                                        true
                                                    }
                                                })
                                        });
                                    })),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(180.))
                            .child(crate::ui::clean_input(&self.log_search, window, cx)),
                    )
                    .when(segment != LogSegment::App, |el| {
                        el.child(
                            div()
                                .w(px(210.))
                                .flex_none()
                                .child(crate::ui::clean_select_disableable(
                                    &self.log_instance_select,
                                    false,
                                    window,
                                    cx,
                                    instance_disabled,
                                )),
                        )
                    })
                    .child(
                        div()
                            .w(px(190.))
                            .flex_none()
                            .child(crate::ui::clean_select(&self.log_level_select, false, window, cx)),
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
                        .id("logs-empty")
                        .role(Role::Paragraph)
                        .aria_label(message)
                        .test_support()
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
                    let message: AnyElement = match launching_display(&line.message) {
                        Some((collapsed, full)) => {
                            let seq = line.seq;
                            let expanded = self.log_expanded.contains(&seq);
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(2.))
                                .child(
                                    h_flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(div().text_color(theme::text_primary()).child(
                                            styled_text(
                                                &collapsed,
                                                needle.as_deref(),
                                                highlight_bg,
                                            ),
                                        ))
                                        .child({
                                            let cmd_label = if expanded {
                                                "Hide command"
                                            } else {
                                                "Show command"
                                            };
                                            div()
                                                .id(format!("logs-cmd-{seq}"))
                                                .role(Role::Button)
                                                .aria_label(cmd_label)
                                                .test_support()
                                                .cursor_pointer()
                                                .flex_none()
                                                .text_xs()
                                                .text_color(theme::text_secondary())
                                                .underline()
                                                .hover(|style| {
                                                    style.text_color(theme::text_primary())
                                                })
                                                .focus_visible(|style| {
                                                    style
                                                        .rounded(theme::RADIUS_FIELD)
                                                        .border_1()
                                                        .border_color(theme::focus_ring())
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if this.log_expanded.contains(&seq) {
                                                        this.log_expanded.remove(&seq);
                                                    } else {
                                                        this.log_expanded.insert(seq);
                                                    }
                                                    cx.notify();
                                                }))
                                                .child(cmd_label)
                                        }),
                                )
                                .when(expanded, |this| {
                                    this.child(
                                        div()
                                            .id(format!("logs-cmd-full-{seq}"))
                                            .role(Role::Paragraph)
                                            .aria_label(full.clone())
                                            .test_support()
                                            .text_color(theme::text_muted())
                                            .child(full.clone()),
                                    )
                                })
                                .into_any_element()
                        }
                        None => div()
                            .flex_1()
                            .min_w_0()
                            .text_color(theme::text_primary())
                            .child(styled_text(&line.message, needle.as_deref(), highlight_bg))
                            .into_any_element(),
                    };
                    log_row(line, needle.as_deref(), highlight_bg, message).into_any_element()
                })
                .collect();
            div()
                .relative()
                .flex_1()
                .w_full()
                .min_h_0()
                .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
                .child(
                    div()
                        .id("console-logs-scroll")
                        .size_full()
                        .flex()
                        .flex_col()
                        .track_scroll(&self.logs_scroll.clone())
                        .overflow_y_scroll()
                        .lock_scroll_axis()
                        .child(
                            v_flex()
                                .flex_none()
                                .h_auto()
                                .min_h_full()
                                .w_full()
                                .p(px(14.))
                                .gap(px(4.))
                                .font_family("Consolas")
                                .text_xs()
                                .children(rows),
                        ),
                )
                .child(Scrollbar::vertical(&self.logs_scroll.clone()))
                .into_any_element()
        };

        v_flex()
            .w_full()
            .h_full()
            .min_h_0()
            .rounded(theme::RADIUS_SURFACE)
            .border_1()
            .border_color(theme.border)
            .bg(theme::bg_card())
            .overflow_hidden()
            .child(
                div()
                    .w_full()
                    .px(px(14.))
                    .py(px(10.))
                    .border_b_1()
                    .border_color(theme.border)
                    .child(toolbar),
            )
            .child(body)
            .child(
                h_flex()
                    .id("logs-footer")
                    .role(Role::Status)
                    .aria_label(format!("Showing {shown} of {total} lines"))
                    .test_support()
                    .w_full()
                    .px(px(14.))
                    .py(px(8.))
                    .justify_between()
                    .items_center()
                    .border_t_1()
                    .border_color(theme.border)
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!("Showing {shown} of {total} lines"))
                    .when(!self.logs_pinned && shown > 0, |el| {
                        el.child(
                            crate::ui::btn("logs-follow-latest")
                                .xsmall()
                                .ghost()
                                .icon(LucideIcon::ArrowDown)
                                .label("Follow latest")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.logs_pinned = true;
                                    this.logs_scroll.scroll_to_bottom();
                                    cx.notify();
                                })),
                        )
                    }),
            )
    }
}

fn source_tooltip_text(snapshot: &InstanceSnapshot) -> String {
    let name = snapshot.name.trim();
    if name.is_empty() {
        format!(":{} (instance {})", snapshot.port, snapshot.id)
    } else {
        format!(":{} {} (instance {})", snapshot.port, name, snapshot.id)
    }
}

fn log_row(
    line: &LogLine,
    needle: Option<&str>,
    highlight_bg: gpui_kit::Hsla,
    message: AnyElement,
) -> impl IntoElement {
    let chip = match line.level {
        crate::backend::log_store::LogLevel::Warn => {
            Some(crate::ui::warning_badge("WARN").into_any_element())
        }
        crate::backend::log_store::LogLevel::Error => {
            Some(crate::ui::error_badge("ERROR").into_any_element())
        }
        _ => None,
    };
    let source_tooltip = match &line.source {
        crate::backend::log_store::LogSource::Server(snapshot) => {
            Some(source_tooltip_text(snapshot))
        }
        crate::backend::log_store::LogSource::App => None,
    };
    let source_div = div()
        .id(format!("logs-src-{}", line.seq))
        .flex_none()
        .w(px(100.))
        .truncate()
        .text_color(theme::text_secondary())
        .child(source_label(line));
    let source_div = match source_tooltip {
        Some(text) => source_div.tooltip(move |window, cx| {
            let text = SharedString::from(text.clone());
            Tooltip::element(move |_, _| div().child(text.clone())).build(window, cx)
        }),
        None => source_div,
    };
    h_flex()
        .id(format!("logs-row-{}", line.seq))
        .role(Role::ListItem)
        .aria_label(line.message.clone())
        .test_support()
        .w_full()
        .min_w_0()
        .gap(px(12.))
        .items_start()
        .child(
            div()
                .flex_none()
                .w(px(64.))
                .text_color(theme::text_muted())
                .child(line.time_label.clone()),
        )
        .child(source_div)
        .child(
            div()
                .flex()
                .flex_none()
                .w(px(52.))
                .when_some(chip, |this, badge| this.child(badge)),
        )
        .child(
            div()
                .flex_none()
                .w(px(92.))
                .truncate()
                .text_color(theme::text_muted())
                .child(styled_text(
                    line.category.as_deref().unwrap_or(""),
                    needle,
                    highlight_bg,
                )),
        )
        .child(message)
}

fn launching_display(message: &str) -> Option<(String, String)> {
    let rest = message.strip_prefix("Launching ")?;
    let (command, pid_suffix) = rest.split_once(" (pid ")?;
    let pid = pid_suffix.strip_suffix(')')?;
    if pid.is_empty() || !pid.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    Some((
        format!("Launching llama-server (pid {pid})"),
        command.to_string(),
    ))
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
#[cfg(test)]
mod tests {
    use super::{launching_display, source_tooltip_text};
    use crate::backend::log_store::InstanceSnapshot;

    #[test]
    fn launching_line_collapses_to_pid_summary() {
        let shown = launching_display(
            "Launching C:\\app\\llama-server.exe --host 127.0.0.1 --port 8080 (pid 13120)",
        );
        assert_eq!(
            shown,
            Some((
                "Launching llama-server (pid 13120)".to_string(),
                "C:\\app\\llama-server.exe --host 127.0.0.1 --port 8080".to_string(),
            ))
        );
    }

    #[test]
    fn non_launching_lines_stay_plain() {
        assert_eq!(launching_display("llama-server pid 13120"), None);
        assert_eq!(launching_display("Launching llama-server (pid abc)"), None);
    }

    #[test]
    fn source_tooltip_shows_port_full_name_and_instance() {
        let snapshot = InstanceSnapshot {
            id: 7,
            name: "gemma-4-E4B-it-qat-UD".to_string(),
            port: 8080,
        };
        assert_eq!(
            source_tooltip_text(&snapshot),
            ":8080 gemma-4-E4B-it-qat-UD (instance 7)"
        );
        let unnamed = InstanceSnapshot {
            id: 8,
            name: String::new(),
            port: 8081,
        };
        assert_eq!(source_tooltip_text(&unnamed), ":8081 (instance 8)");
    }
}
