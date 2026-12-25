use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, Sizable as _, ThemeStyled as _, chart::LineChart, h_flex, spinner::Spinner, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, Bounds, Context, Element, ElementId,
    GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId,
    MouseDownEvent, ParentElement as _, Pixels, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, px, relative,
};
use std::{cell::Cell, rc::Rc};

use crate::LlamaManagerApp;
use crate::backend::log_parse::format_bytes;
use crate::backend::server::{self, ServerInstance};
use crate::ui::theme;

use super::detail::{format_count, stats_rows, vram_used_for_display};

impl LlamaManagerApp {
    pub(super) fn render_chart_and_memory(&mut self, cx: &mut Context<Self>) -> gpui_kit::Div {
        let plan = self.launcher_plan(cx);
        let chart = self.render_chart(cx);
        let memory = self.render_memory_card(plan, cx);
        h_flex()
            .w_full()
            .gap(px(16.))
            .items_stretch()
            .flex_wrap()
            .child(chart)
            .child(memory)
    }

    fn render_chart(&mut self, cx: &mut Context<Self>) -> gpui_kit::Div {
        let selected = if self.show_launcher {
            None
        } else {
            self.selected().cloned()
        };
        let ready = selected.as_ref().map(|s| s.is_ready()).unwrap_or(false);
        let busy = selected
            .as_ref()
            .map(|s| s.is_generating())
            .unwrap_or(false);
        let short = selected
            .as_ref()
            .map(|s| s.short_name.clone())
            .unwrap_or_default();
        let latest = selected
            .as_ref()
            .and_then(|s| s.metrics().predicted_tps)
            .filter(|_| ready && busy);
        let window_label = selected
            .as_ref()
            .map(|s| {
                let secs = s.uptime().as_secs();
                if secs < 120 {
                    format!("{}s ago", secs.max(1))
                } else {
                    "2 min ago".to_string()
                }
            })
            .unwrap_or_else(|| "2 min ago".to_string());
        let average = selected.as_ref().and_then(|s| {
            let values: Vec<f32> = s.history().iter().copied().filter(|v| *v > 0.0).collect();
            if values.is_empty() {
                None
            } else {
                Some(values.iter().sum::<f32>() / values.len() as f32)
            }
        });
        let stats = selected.as_ref().map(stats_rows).unwrap_or_default();
        let stats_name = if short.is_empty() {
            "No model".to_string()
        } else {
            short.clone()
        };

        let mut points: Vec<(String, f32)> = Vec::with_capacity(60);
        let history: Vec<f32> = selected
            .as_ref()
            .map(|server| server.history().iter().copied().collect())
            .unwrap_or_default();
        let peak = history.iter().copied().fold(0.0, f32::max);
        let pad = 60usize.saturating_sub(history.len());
        for index in 0..60 {
            let value = if index < pad {
                0.0
            } else {
                history.get(index - pad).copied().unwrap_or(0.0)
            };
            points.push((index.to_string(), value));
        }
        let y_max = if ready {
            (peak * 1.2).max(10.0).ceil()
        } else {
            100.0
        };

        let chart = LineChart::new(points)
            .id("generation-speed-chart")
            .x(|point: &(String, f32)| point.0.clone())
            .y(|point: &(String, f32)| point.1)
            .stroke(if ready {
                theme::accent()
            } else {
                theme::step()
            })
            .linear()
            .interactive(false)
            .x_axis(false)
            .grid(true)
            .grid_dashed(true)
            .y_domain(0.0, y_max)
            .y_tick_count(3)
            .y_axis(true);
        let mut chart_body = div().relative().w_full().h(px(190.)).child(chart);
        if !ready {
            chart_body = chart_body.child(
                v_flex()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .right(px(0.))
                    .bottom(px(0.))
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(theme::text_muted())
                    .child(if selected.is_some() {
                        h_flex()
                            .gap(px(6.))
                            .items_center()
                            .child(Spinner::new().xsmall().color(theme::text_muted()))
                            .child("Loading model…")
                            .into_any_element()
                    } else {
                        "Start a model to measure speed".into_any_element()
                    }),
            );
        }
        let chart_body: gpui_kit::AnyElement = chart_body.into_any_element();

        let stats_open = self.stats_open;
        let stats_button_bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let stats_button_bounds_canvas = stats_button_bounds.clone();
        let stats_button = div()
            .relative()
            .child(
                crate::ui::btn("overview-stats-btn")
                    .small()
                    .aria_expanded(stats_open)
                    .label("Stats")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.stats_open = !this.stats_open;
                        cx.notify();
                    })),
            )
            .child(
                canvas(
                    move |bounds, _, _| {
                        // Prepaint bounds already include the scroll offset, so
                        // they share the coordinate space of mouse positions.
                        stats_button_bounds_canvas.set(bounds);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );

        let stats_panel = stats_open.then(|| {
            let muted = theme::text_muted();
            let secondary = theme::text_secondary();
            let button_bounds = stats_button_bounds.clone();
            let mut column = v_flex()
                .id("overview-stats-panel")
                .role(Role::Dialog)
                .aria_label("Statistics")
                .test_support()
                .absolute()
                .top(px(60.))
                .right(px(20.))
                .w(px(268.))
                .gap(px(2.))
                .p(px(12.))
                .popover_style(cx)
                .on_mouse_down_out(cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let bounds = button_bounds.get();
                    let position = event.position;
                    let on_button = position.x >= bounds.left()
                        && position.x <= bounds.right()
                        && position.y >= bounds.top()
                        && position.y <= bounds.bottom();
                    if on_button {
                        return;
                    }
                    this.stats_open = false;
                    cx.notify();
                }))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(div().text_sm().font_medium().child("Statistics"))
                        .child(div().text_xs().text_color(muted).child(stats_name.clone())),
                );
            for (section, label, value) in &stats {
                if *section {
                    column = column.child(
                        div()
                            .pt(px(10.))
                            .pb(px(2.))
                            .text_xs()
                            .text_color(muted)
                            .child(label.clone()),
                    );
                } else {
                    let display_value = value.clone().unwrap_or_else(|| "N/A".into());
                    column = column.child(
                        h_flex()
                            .id(ElementId::Name(SharedString::from(format!(
                                "stats-row-{label}"
                            ))))
                            .role(Role::Label)
                            .aria_label(format!("{label}: {display_value}"))
                            .test_support()
                            .w_full()
                            .h(px(26.))
                            .justify_between()
                            .items_center()
                            .text_xs()
                            .text_color(secondary)
                            .child(label.clone())
                            .child(
                                div()
                                    .font_family("Consolas")
                                    .text_color(if value.is_some() {
                                        cx.theme().foreground
                                    } else {
                                        muted
                                    })
                                    .child(display_value),
                            ),
                    );
                }
            }
            let motion = cx.theme().motion_tokens().clone();
            let easing = motion.easing_enter.clone();
            column
                .child(
                    div()
                        .pt(px(10.))
                        .text_xs()
                        .text_color(muted)
                        .child("Read from llama-server /metrics"),
                )
                .with_animation(
                    "overview-stats-entrance",
                    Animation::new(motion.duration_fast)
                        .with_easing(move |delta| easing.sample(delta)),
                    |el, delta| {
                        let clamped = delta.clamp(0., 1.);
                        el.opacity(clamped).top(px(60. + (1. - clamped) * 4.))
                    },
                )
        });

        let mut card = v_flex()
            .flex_1()
            .flex_basis(px(0.))
            .min_w(px(340.))
            .p(px(20.))
            .gap(px(4.))
            .relative()
            .rounded(theme::RADIUS_SURFACE)
            .bg(theme::bg_card())
            .border_1()
            .border_color(theme::border_subtle())
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .justify_between()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(8.))
                            .items_center()
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_sm()
                                    .font_medium()
                                    .child("Generation speed"),
                            )
                            .when(!short.is_empty(), |el| {
                                el.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_xs()
                                        .text_color(theme::text_muted())
                                        .child(format!("· {short}")),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap(px(10.))
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_family("Consolas")
                                    .text_color(theme::text_muted())
                                    .child(match average {
                                        Some(value) => format!("avg {value:.1} tok/s"),
                                        None => "N/A".to_string(),
                                    }),
                            )
                            .child(stats_button),
                    ),
            )
            .child(
                h_flex()
                    .items_end()
                    .gap(px(8.))
                    .mt(px(8.))
                    .child(
                        div()
                            .text_2xl()
                            .line_height(px(24.))
                            .font_medium()
                            .font_family("Consolas")
                            .text_color(if latest.is_some() {
                                theme::text_primary()
                            } else if ready {
                                theme::text_secondary()
                            } else {
                                theme::text_muted()
                            })
                            .child(match latest {
                                Some(value) => format!("{value:.1}"),
                                None if ready => "Idle".to_string(),
                                None => "N/A".to_string(),
                            }),
                    )
                    .when(latest.is_some(), |el| {
                        el.child(
                            div()
                                .text_sm()
                                .line_height(px(14.))
                                .pb(px(1.))
                                .text_color(theme::text_muted())
                                .child("tok/s"),
                        )
                    }),
            )
            .child(chart_body)
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .mt(px(8.))
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(theme::text_muted())
                    .child(window_label)
                    .child("now"),
            );

        if let Some(panel) = stats_panel {
            card = card.child(clipped_deferred(panel));
        }
        card
    }

    fn render_memory_card(
        &mut self,
        plan: server::LauncherPlan,
        _cx: &mut Context<Self>,
    ) -> gpui_kit::Div {
        let devices = self.gpu_devices.clone();
        let multi = devices.len() > 1;
        let selected_id = self.selected_instance;
        let instances: Vec<ServerInstance> = self.supervisor.instances().to_vec();
        let show_ghost = self.show_launcher;
        let live = self
            .hw_live
            .lock()
            .map(|value| value.clone())
            .unwrap_or_default();
        let muted = theme::text_muted();
        let secondary = theme::text_secondary();
        let accent = theme::accent();

        let mut card = v_flex()
            .flex_1()
            .flex_basis(px(0.))
            .min_w(px(340.))
            .p(px(20.))
            .gap(px(4.))
            .rounded(theme::RADIUS_SURFACE)
            .bg(theme::bg_card())
            .border_1()
            .border_color(theme::border_subtle())
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(div().text_sm().font_medium().child("GPU memory"))
                    .child(div().text_xs().text_color(muted).child(if multi {
                        format!("{} GPUs", devices.len())
                    } else {
                        String::new()
                    })),
            );

        if devices.is_empty() {
            card = card.child(
                div()
                    .mt(px(16.))
                    .text_sm()
                    .text_color(muted)
                    .child("No GPU devices reported by the backend."),
            );
        }

        for (index, device) in devices.iter().enumerate() {
            let total = device.total_bytes.max(1);
            let list_used = device.total_bytes.saturating_sub(device.free_bytes);
            let used = if multi {
                list_used
            } else {
                vram_used_for_display(Some(list_used), live.vram_used).unwrap_or(list_used)
            };
            let on_device: Vec<&ServerInstance> = instances
                .iter()
                .filter(|server| match server.gpu {
                    Some(gpu) => gpu == index,
                    None => index == 0,
                })
                .collect();
            let reserved: u64 = on_device
                .iter()
                .filter_map(|server| server.memory_total())
                .fold(0u64, u64::saturating_add);

            let mut segments: Vec<gpui_kit::Div> = Vec::new();
            for server in &on_device {
                if let Some(memory) = server.memory_total() {
                    segments.push(
                        div()
                            .h_full()
                            .w(relative((memory as f32 / total as f32).clamp(0.0, 1.0)))
                            .bg(if selected_id == Some(server.id) {
                                accent
                            } else {
                                theme::text_secondary()
                            }),
                    );
                }
            }
            if show_ghost && let Some(memory) = plan.estimate.total {
                let fits = plan.fits.unwrap_or(true);
                segments.push(
                    div()
                        .h_full()
                        .w(relative((memory as f32 / total as f32).clamp(0.0, 1.0)))
                        .bg(if fits {
                            accent.opacity(0.18)
                        } else {
                            theme::warning().opacity(0.18)
                        })
                        .border_1()
                        .border_color(if fits { accent } else { theme::warning() }),
                );
            }
            let other = other_vram_bytes(used, reserved, multi, live.llama_vram);
            segments.push(
                div()
                    .h_full()
                    .w(relative((other as f32 / total as f32).clamp(0.0, 1.0)))
                    .bg(theme::step()),
            );

            // Only the outer ends follow the pill track; inner joints stay square.
            let last = segments.len().saturating_sub(1);
            let mut bar = h_flex().w_full().h(px(8.)).gap(px(2.));
            for (index, segment) in segments.into_iter().enumerate() {
                bar = bar.child(
                    segment
                        .when(index == 0, |el| el.rounded_l_full())
                        .when(index == last, |el| el.rounded_r_full()),
                );
            }

            card = card.child(
                v_flex()
                    .w_full()
                    .mt(px(16.))
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .gap(px(12.))
                            .justify_between()
                            .items_center()
                            .child(
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(8.))
                                    .items_center()
                                    .text_sm()
                                    .text_color(secondary)
                                    .child(div().flex_shrink_0().child(if multi {
                                        format!("GPU {index}")
                                    } else {
                                        "VRAM".to_string()
                                    }))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(device.name.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .text_color(secondary)
                                    .child(format!(
                                        "{} / {}",
                                        format_bytes(used),
                                        format_bytes(device.total_bytes)
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .rounded_full()
                            .overflow_hidden()
                            .bg(theme::raised())
                            .child(bar),
                    ),
            );
        }

        let mut legend = v_flex().w_full().mt(px(16.)).gap(px(2.));
        for server in &instances {
            legend = legend.child(legend_row(
                &server.short_name,
                server
                    .memory_total()
                    .map(format_bytes)
                    .unwrap_or_else(|| "N/A".into()),
                if selected_id == Some(server.id) {
                    accent
                } else {
                    theme::text_secondary()
                },
                muted,
                secondary,
            ));
        }
        if show_ghost {
            legend = legend.child(legend_row(
                "New model",
                plan.estimate
                    .total
                    .map(format_bytes)
                    .unwrap_or_else(|| "N/A".into()),
                if plan.fits.unwrap_or(true) {
                    accent
                } else {
                    theme::warning()
                },
                muted,
                secondary,
            ));
        }
        let reserved_first: u64 = instances
            .iter()
            .filter(|server| matches!(server.gpu, None | Some(0)))
            .filter_map(|server| server.memory_total())
            .fold(0u64, u64::saturating_add);
        legend = legend.child(legend_row(
            "Other apps",
            devices
                .first()
                .map(|device| {
                    let list_used = device.total_bytes.saturating_sub(device.free_bytes);
                    let used = if multi {
                        list_used
                    } else {
                        vram_used_for_display(Some(list_used), live.vram_used).unwrap_or(list_used)
                    };
                    format_bytes(other_vram_bytes(
                        used,
                        reserved_first,
                        multi,
                        live.llama_vram,
                    ))
                })
                .unwrap_or_else(|| "N/A".into()),
            theme::step(),
            muted,
            secondary,
        ));
        card = card.child(legend);

        card = card.child(
            div()
                .w_full()
                .h(px(1.))
                .my(px(16.))
                .bg(theme::border_subtle()),
        );

        let selected = if show_ghost {
            None
        } else {
            instances
                .iter()
                .find(|server| Some(server.id) == selected_id)
        };
        let context_body = match selected {
            Some(server) if server.is_ready() => {
                let percent = server.context_percent().unwrap_or(0.0);
                let used = server.metrics().ctx_used.unwrap_or(0);
                let total = server.metrics().ctx_total.unwrap_or(0);
                let busy = server.metrics().busy_slots.unwrap_or(0);
                let slots = server.metrics().total_slots.unwrap_or(0);
                v_flex()
                    .w_full()
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(secondary)
                                    .child("Context in use"),
                            )
                            .child(
                                div()
                                    .font_family("Consolas")
                                    .text_sm()
                                    .child(format!("{percent:.0}%")),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(6.))
                            .rounded(theme::RADIUS_BAR_TRACK)
                            .bg(theme::raised())
                            .overflow_hidden()
                            .child(
                                div()
                                    .h_full()
                                    .w(relative((percent / 100.0).clamp(0.0, 1.0)))
                                    .rounded(theme::RADIUS_BAR_TRACK)
                                    .bg(if percent > 85.0 {
                                        theme::warning()
                                    } else {
                                        theme::text_secondary()
                                    }),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .text_xs()
                            .text_color(muted)
                            .child(format!(
                                "{} of {} tokens · approx",
                                format_count(used as u64),
                                format_count(total as u64)
                            ))
                            .child(format!("{busy} of {slots} slots busy")),
                    )
            }
            _ => v_flex()
                .w_full()
                .gap(px(8.))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_sm()
                                .text_color(secondary)
                                .child("Context in use"),
                        )
                        .child(
                            div()
                                .font_family("Consolas")
                                .text_sm()
                                .text_color(muted)
                                .child("N/A"),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(6.))
                        .rounded(theme::RADIUS_BAR_TRACK)
                        .bg(theme::raised()),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .text_xs()
                        .text_color(muted)
                        .child("No model ready")
                        .child("N/A"),
                ),
        };
        card.child(context_body)
    }
}

fn legend_row(
    label: &str,
    value: String,
    swatch: gpui_kit::Hsla,
    muted: gpui_kit::Hsla,
    secondary: gpui_kit::Hsla,
) -> gpui_kit::Div {
    h_flex()
        .w_full()
        .h(px(26.))
        .justify_between()
        .items_center()
        .text_xs()
        .text_color(secondary)
        .child(
            h_flex()
                .gap(px(8.))
                .items_center()
                .child(div().size(px(8.)).rounded(px(2.)).bg(swatch))
                .child(label.to_string()),
        )
        .child(div().font_family("Consolas").text_color(muted).child(value))
}

/// Paints its child on top of the surrounding tree like [`gpui_kit::deferred`],
/// but keeps the content mask of the element's ancestors. A popover built this
/// way stays clipped by the scroll container it belongs to instead of escaping
/// to a window-level layer.
struct ClippedDeferred {
    child: Option<AnyElement>,
}

fn clipped_deferred(child: impl IntoElement) -> ClippedDeferred {
    ClippedDeferred {
        child: Some(child.into_any_element()),
    }
}

impl Element for ClippedDeferred {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui_kit::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout_id = self.child.as_mut().unwrap().request_layout(window, cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let child = self.child.take().unwrap();
        let element_offset = window.element_offset();
        let content_mask = window.content_mask();
        window.defer_draw(child, element_offset, 0, Some(content_mask));
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }
}

fn other_vram_bytes(used: u64, reserved: u64, multi: bool, live_llama_vram: Option<u64>) -> u64 {
    let llama = if !multi {
        live_llama_vram.unwrap_or(reserved)
    } else {
        reserved
    };
    used.saturating_sub(llama)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_vram_prefers_live_process_vram_on_single_gpu() {
        let used = 3_500_000_000;
        let reserved = 4_600_000_000;
        let live_llama = Some(2_700_000_000);
        assert_eq!(
            other_vram_bytes(used, reserved, false, live_llama),
            800_000_000
        );
        assert_eq!(other_vram_bytes(used, reserved, true, live_llama), 0);
        assert_eq!(other_vram_bytes(used, reserved, false, None), 0);
    }
}
