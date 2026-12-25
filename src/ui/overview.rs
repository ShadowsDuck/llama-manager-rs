use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Sizable as _, ThemeStyled as _, button::ButtonVariants as _,
    chart::LineChart, h_flex, spinner::Spinner, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, Bounds, Context, Element, ElementId,
    GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId,
    MouseDownEvent, ParentElement as _, Pixels, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, ease_in_out, px, relative,
};
use std::{cell::Cell, rc::Rc, time::Duration};

use crate::LlamaManagerApp;
use crate::backend::log_parse::{self, format_bytes};
use crate::backend::server::{self, ServerInstance};
use crate::ui::theme;

impl LlamaManagerApp {
    pub fn render_overview(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tabs = self.render_instance_tabs(cx);
        let hero = if self.show_launcher || self.supervisor.is_empty() {
            self.render_launcher(window, cx).into_any_element()
        } else {
            self.render_detail(cx).into_any_element()
        };
        let stats = self.render_stats_strip(cx);
        let lower = self.render_chart_and_memory(cx);
        let logs = self.render_recent_logs(cx);

        v_flex()
            .w_full()
            .gap(px(14.))
            .child(tabs)
            .child(hero)
            .child(stats)
            .child(lower)
            .child(logs)
    }

    fn render_instance_tabs(&mut self, cx: &mut Context<Self>) -> gpui_kit::Div {
        let mut row = h_flex().w_full().gap(px(8.)).flex_wrap().items_stretch();
        let accent = theme::accent();
        let muted = theme::text_muted();

        for server in self.supervisor.instances() {
            let id = server.id;
            let selected = self.selected_instance == Some(id) && !self.show_launcher;
            let ready = server.is_ready();
            let busy = server.is_generating();
            let phase = server.state();
            let short = server.short_name.clone();
            let port = server.port;
            let status = if ready && busy {
                format!("{:.1} tok/s", server.metrics().predicted_tps.unwrap_or(0.0))
            } else if ready {
                "Idle".to_string()
            } else {
                server.state_label().to_string()
            };
            row = row.child(
                v_flex()
                    .id(("inst-tab", id as usize))
                    .role(Role::Button)
                    .aria_label(format!("{short} :{port}"))
                    .test_support()
                    .w(px(240.))
                    .p(px(12.))
                    .gap(px(4.))
                    .rounded(theme::RADIUS_CARD)
                    .border_1()
                    .border_color(if selected {
                        theme::border_subtle()
                    } else {
                        theme::border_subtle().opacity(0.0)
                    })
                    .bg(if selected {
                        theme::step()
                    } else {
                        theme::bg_card().opacity(0.0)
                    })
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
                    .hover(move |style| {
                        if !selected {
                            style.bg(theme::raised())
                        } else {
                            style
                        }
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected_instance = Some(id);
                        this.show_launcher = false;
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .min_w_0()
                            .gap(px(8.))
                            .items_center()
                            .child(live_dot(
                                ElementId::Name(SharedString::from(format!("tab-dot-{id}"))),
                                phase,
                                ready,
                                busy,
                                accent,
                                theme::step(),
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .font_medium()
                                    .child(short),
                            ),
                    )
                    .child(
                        h_flex()
                            .justify_between()
                            .text_xs()
                            .text_color(muted)
                            .font_family("Consolas")
                            .child(format!(":{port}"))
                            .child(status),
                    ),
            );
        }

        row.child(
            div()
                .id("add-instance")
                .role(Role::Button)
                .aria_label("+ Add model")
                .test_support()
                .h(px(70.))
                .px(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_CARD)
                .border_1()
                .border_dashed()
                .border_color(theme::border_input())
                .text_color(theme::text_secondary())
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
                .hover(move |style| style.bg(theme::raised()).text_color(theme::text_primary()))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_launcher = true;
                    cx.notify();
                }))
                .child("+ Add model"),
        )
    }

    fn render_launcher(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let plan = self.launcher_plan(cx);
        let multi = self.gpu_devices.len() > 1;
        let has_instances = !self.supervisor.is_empty();
        let muted = theme::text_muted();
        let warn = theme::warning();

        let gpu_label = match plan.gpu {
            Some(index) => format!("GPU {index}"),
            None if multi => "Auto".to_string(),
            None => self
                .gpu_devices
                .first()
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "Auto".to_string()),
        };

        let message: (SharedString, gpui_kit::Hsla) = if self.local_models.is_empty() {
            (
                "Add or link a .gguf model in Models to start.".into(),
                muted,
            )
        } else {
            match (plan.estimate.total, plan.free, plan.fits) {
                (Some(total), Some(free), Some(true)) => (
                    format!(
                        "Needs about {} · {} free",
                        format_bytes(total),
                        format_bytes(free)
                    )
                    .into(),
                    muted,
                ),
                (Some(total), Some(free), Some(false)) => (
                    format!(
                        "Needs about {} but only {} free. Pick a lighter profile or stop a model.",
                        format_bytes(total),
                        format_bytes(free)
                    )
                    .into(),
                    warn,
                ),
                _ => ("Memory estimate unavailable for this model.".into(), muted),
            }
        };

        v_flex()
            .w_full()
            .gap(px(12.))
            .when(has_instances, |el| {
                el.child(div().text_xs().text_color(muted).child("Add model"))
            })
            .child(
                h_flex()
                    .w_full()
                    .gap(px(16.))
                    .flex_wrap()
                    .items_end()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(240.))
                            .gap(px(4.))
                            .child(field_label("Model", muted))
                            .child(crate::ui::clean_select(
                                &self.model_select,
                                false,
                                window,
                                cx,
                            )),
                    )
                    .child(
                        crate::ui::btn("launcher-start")
                            .primary()
                            .label("Start server")
                            .icon(LucideIcon::Play)
                            .disabled(self.models_loading || self.local_models.is_empty())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_instance(window, cx);
                            })),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap(px(8.))
                    .flex_wrap()
                    .items_center()
                    .child(chip("Context", format_context(plan.context_size)))
                    .child(chip("KV cache", plan.kv_type.clone()))
                    .when(multi, |el| el.child(chip("Estimate on", gpu_label)))
                    .child(chip("Port", plan.port.to_string()))
                    .child(
                        div()
                            .id("launcher-edit-model")
                            .role(Role::Button)
                            .aria_label("Edit model settings")
                            .test_support()
                            .cursor_pointer()
                            .text_xs()
                            .text_color(theme::text_secondary())
                            .underline()
                            .hover(|style| style.text_color(theme::text_primary()))
                            .focus_visible(|style| {
                                style
                                    .rounded(theme::RADIUS_FIELD)
                                    .border_1()
                                    .border_color(theme::focus_ring())
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(path) = this.active_model_path(cx) {
                                    this.open_model_settings(&path, window, cx);
                                }
                                cx.notify();
                            }))
                            .child("Edit model settings"),
                    ),
            )
            .child(div().text_xs().text_color(message.1).child(message.0))
    }

    fn render_detail(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(server) = self.selected() else {
            return div().into_any_element();
        };
        let theme = cx.theme();
        let id = server.id;
        let name = server.short_name.clone();
        let ready = server.is_ready();
        let busy = server.is_generating();
        let state = server.state_label().to_string();
        let uptime = format_duration(server.uptime());
        let endpoint = format!(
            "http://{}:{}/v1",
            server::connect_host(&server.host),
            server.port
        );
        let port = server.port;
        let context = server.context;
        let layers = server.layers;
        let kv = server.kv_type.clone();
        let test_pending = server.test_pending();
        let secondary = theme::text_secondary();
        let accent = theme::accent();
        let warning = theme::warning();
        let negative = theme::negative_text();
        let endpoint_for_copy = endpoint.clone();
        let edit_path = server.model_path.clone();

        v_flex()
            .w_full()
            .gap(px(12.))
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .justify_between()
                    .items_start()
                    .gap(px(16.))
                    .flex_wrap()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(
                                h_flex()
                                    .min_w_0()
                                    .gap(px(12.))
                                    .items_center()
                                    .child(live_dot(
                                        "detail-dot",
                                        server.state(),
                                        ready,
                                        busy,
                                        accent,
                                        theme::step(),
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_2xl()
                                            .font_medium()
                                            .text_color(theme.foreground)
                                            .child(name),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap(px(16.))
                                    .text_sm()
                                    .text_color(secondary)
                                    .child(state)
                                    .child(div().font_family("Consolas").child(uptime)),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(
                                crate::ui::btn(("test-request", id as usize))
                                    .small()
                                    .label(if test_pending {
                                        "Testing…"
                                    } else {
                                        "Send test request"
                                    })
                                    .disabled(!ready || test_pending)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.send_test_request(id, window, cx);
                                    })),
                            )
                            .child(
                                crate::ui::btn(("stop-instance", id as usize))
                                    .small()
                                    .danger()
                                    .label("Stop")
                                    .icon(LucideIcon::Square)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.stop_instance(id, window, cx);
                                    })),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap(px(8.))
                    .flex_wrap()
                    .items_center()
                    .child(chip("Context", format_context(context)))
                    .child(chip("Layers", layers.to_string()))
                    .child(chip("KV", kv))
                    .child(
                        div()
                            .id("detail-edit-model")
                            .role(Role::Button)
                            .aria_label("Edit model settings")
                            .test_support()
                            .cursor_pointer()
                            .text_xs()
                            .text_color(theme::text_secondary())
                            .underline()
                            .hover(|style| style.text_color(theme::text_primary()))
                            .focus_visible(|style| {
                                style
                                    .rounded(theme::RADIUS_FIELD)
                                    .border_1()
                                    .border_color(theme::focus_ring())
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_model_settings(&edit_path, window, cx);
                                cx.notify();
                            }))
                            .child("Edit model settings"),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .justify_between()
                    .items_center()
                    .gap(px(12.))
                    .p(px(4.))
                    .pl(px(12.))
                    .rounded(theme::RADIUS_CARD)
                    .bg(theme::raised())
                    .font_family("Consolas")
                    .text_sm()
                    .child(div().flex_1().min_w_0().truncate().child(endpoint))
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .child(
                                crate::ui::btn(("copy-endpoint", id as usize))
                                    .xsmall()
                                    .label("Copy")
                                    .icon(LucideIcon::Copy)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            endpoint_for_copy.clone(),
                                        ));
                                        this.push_toast(
                                            crate::models::ToastKind::Info,
                                            "Endpoint copied",
                                            endpoint_for_copy.clone(),
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                crate::ui::btn(("open-webui", id as usize))
                                    .xsmall()
                                    .primary()
                                    .label("Open WebUI")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.open_webui(id, window, cx);
                                    })),
                            ),
                    ),
            )
            .when(!ready, |el| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(warning)
                        .child(format!("Waiting for llama-server on port {port}…")),
                )
            })
            .when(server.state() == crate::models::RuntimePhase::Error, |el| {
                el.child(
                    div().text_xs().text_color(negative).child(
                        "The server process exited. Check Console Logs, then start it again.",
                    ),
                )
            })
            .into_any_element()
    }

    fn render_stats_strip(&mut self, _cx: &mut Context<Self>) -> gpui_kit::Div {
        let live = self
            .hw_live
            .lock()
            .map(|value| value.clone())
            .unwrap_or_default();
        let hw = self.hw_info.clone();
        let devices = self.gpu_devices.clone();
        let multi = devices.len() > 1;

        let mut strip = h_flex()
            .w_full()
            .flex_wrap()
            .rounded(theme::RADIUS_SURFACE)
            .bg(theme::bg_card())
            .border_1()
            .border_color(theme::border_subtle());

        let cpu_fraction = live
            .cpu_percent
            .map(|value| (value / 100.0).clamp(0.0, 1.0));
        strip = strip.child(stat_cell(
            "CPU",
            format!(
                "{} · {}C/{}T",
                short_cpu_name(&hw.cpu_model),
                hw.cores,
                hw.threads
            ),
            live.cpu_percent
                .map(|value| format!("{:.0}%", value))
                .unwrap_or_else(|| "N/A".into()),
            cpu_fraction,
            true,
            false,
        ));

        let ram_total = live.ram_total;
        let ram_fraction = match (live.ram_used, ram_total) {
            (Some(used), Some(total)) if total > 0 => {
                Some((used as f32 / total as f32).clamp(0.0, 1.0))
            }
            _ => None,
        };
        strip = strip.child(stat_cell(
            "RAM",
            ram_total
                .map(|total| format!("of {}", format_bytes(total)))
                .unwrap_or_else(|| "N/A".into()),
            live.ram_used
                .map(format_bytes)
                .unwrap_or_else(|| "N/A".into()),
            ram_fraction,
            false,
            false,
        ));

        if multi {
            for (index, device) in devices.iter().take(2).enumerate() {
                let used = device.total_bytes.saturating_sub(device.free_bytes);
                let fraction = (device.total_bytes > 0)
                    .then(|| (used as f32 / device.total_bytes as f32).clamp(0.0, 1.0));
                strip = strip.child(stat_cell(
                    &format!("GPU {index}"),
                    device.name.clone(),
                    format!(
                        "{} / {}",
                        format_bytes(used),
                        format_bytes(device.total_bytes)
                    ),
                    fraction,
                    false,
                    true,
                ));
            }
        } else {
            let gpu_fraction = live
                .gpu_percent
                .map(|value| (value / 100.0).clamp(0.0, 1.0));
            strip = strip.child(stat_cell(
                "GPU",
                if hw.gpu_name.is_empty() {
                    "N/A".into()
                } else {
                    hw.gpu_name.clone()
                },
                live.gpu_percent
                    .map(|value| format!("{:.0}%", value))
                    .unwrap_or_else(|| "N/A".into()),
                gpu_fraction,
                false,
                false,
            ));

            let vram_total = devices.first().map(|d| d.total_bytes).or(hw.vram_bytes);
            let list_used = devices
                .first()
                .map(|d| d.total_bytes.saturating_sub(d.free_bytes));
            let vram_used = vram_used_for_display(list_used, live.vram_used);
            let vram_fraction = match (vram_used, vram_total) {
                (Some(used), Some(total)) if total > 0 => {
                    Some((used as f32 / total as f32).clamp(0.0, 1.0))
                }
                _ => None,
            };
            strip = strip.child(stat_cell(
                "VRAM",
                vram_total
                    .map(|total| format!("of {}", format_bytes(total)))
                    .unwrap_or_else(|| "N/A".into()),
                match vram_used {
                    Some(used) => format_bytes(used),
                    None => "N/A".into(),
                },
                vram_fraction,
                false,
                true,
            ));
        }

        strip
    }

    fn render_chart_and_memory(&mut self, cx: &mut Context<Self>) -> gpui_kit::Div {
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

    fn render_recent_logs(&mut self, cx: &mut Context<Self>) -> gpui_kit::Div {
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

fn field_label(label: &str, color: gpui_kit::Hsla) -> gpui_kit::Div {
    div().text_xs().text_color(color).child(label.to_string())
}

fn format_context(tokens: u32) -> String {
    if tokens >= 1024 && tokens.is_multiple_of(1024) {
        format!("{}K", tokens / 1024)
    } else {
        format!("{:.1}K", tokens as f32 / 1024.0)
    }
}

/// Drop the marketing suffix from CPU names so the card shows the model only.
fn short_cpu_name(name: &str) -> String {
    let mut parts: Vec<&str> = name.split_whitespace().collect();
    if parts.len() >= 2 {
        let last = parts.last().copied().unwrap_or_default();
        if last.eq_ignore_ascii_case("processor") || last.eq_ignore_ascii_case("cpu") {
            parts.pop();
        }
    }
    if parts.len() >= 2 {
        let last = parts.last().copied().unwrap_or_default();
        if last.to_ascii_lowercase().ends_with("-core") {
            parts.pop();
        }
    }
    parts.join(" ")
}

fn chip(label: &str, value: impl Into<SharedString>) -> impl IntoElement {
    let value = value.into();
    h_flex()
        .id(ElementId::Name(SharedString::from(label)))
        .role(Role::Label)
        .aria_label(format!("{label}: {value}"))
        .test_support()
        .h(px(24.))
        .px(px(8.))
        .gap(px(4.))
        .items_center()
        .rounded(theme::RADIUS_FIELD)
        .bg(theme::raised())
        .text_xs()
        .text_color(theme::text_muted())
        .child(label.to_string())
        .child(
            div()
                .font_family("Consolas")
                .text_color(theme::text_secondary())
                .child(value),
        )
}

fn live_dot(
    id: impl Into<ElementId>,
    phase: crate::models::RuntimePhase,
    ready: bool,
    busy: bool,
    accent: gpui_kit::Hsla,
    idle: gpui_kit::Hsla,
) -> AnyElement {
    let color = match phase {
        crate::models::RuntimePhase::Error => theme::negative_text(),
        crate::models::RuntimePhase::Starting | crate::models::RuntimePhase::Loading => {
            theme::warning()
        }
        _ if ready => accent,
        _ if busy => accent.opacity(0.65),
        _ => idle,
    };
    let dot = div().size(px(8.)).flex_shrink_0().rounded_full().bg(color);
    if matches!(
        phase,
        crate::models::RuntimePhase::Starting | crate::models::RuntimePhase::Loading
    ) {
        dot.with_animation(
            id,
            Animation::new(Duration::from_millis(1200))
                .repeat()
                .with_easing(ease_in_out),
            |el, delta| {
                let pulse = 1.0 - 0.55 * (1.0 - (delta * 2.0 - 1.0).abs());
                el.opacity(pulse)
            },
        )
        .into_any_element()
    } else {
        dot.into_any_element()
    }
}

fn stat_cell(
    label: &str,
    caption: impl Into<SharedString>,
    value: impl Into<SharedString>,
    fraction: Option<f32>,
    first: bool,
    warn_high: bool,
) -> gpui_kit::Div {
    let fraction = fraction.unwrap_or(0.0).clamp(0.0, 1.0);
    let muted = theme::text_muted();
    let secondary = theme::text_secondary();
    let bar_color = if warn_high && fraction > 0.9 {
        theme::warning()
    } else {
        theme::text_secondary()
    };
    v_flex()
        .flex_1()
        .min_w(px(150.))
        .p(px(18.))
        .gap(px(8.))
        .when(!first, |el| {
            el.border_l_1().border_color(theme::border_subtle())
        })
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap(px(8.))
                .text_sm()
                .text_color(secondary)
                .child(label.to_string())
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .truncate()
                        .child(caption.into()),
                ),
        )
        .child(
            div()
                .font_family("Consolas")
                .text_2xl()
                .font_medium()
                .child(value.into()),
        )
        .child(
            div()
                .w_full()
                .h(px(4.))
                .rounded(theme::RADIUS_BAR)
                .bg(theme::raised())
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(fraction))
                        .rounded(theme::RADIUS_BAR)
                        .bg(bar_color),
                ),
        )
}

/// Picks the VRAM figure for the single-device view. The live PDH sample wins
/// because the device list is a startup snapshot; a zero or missing sample
/// falls back to the list value. The live counter sums every adapter, so
/// multi-GPU views must keep their per-device list value instead.
fn vram_used_for_display(list_used: Option<u64>, live_used: Option<u64>) -> Option<u64> {
    live_used.filter(|used| *used > 0).or(list_used)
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

type StatRow = (bool, String, Option<String>);

fn stats_rows(server: &ServerInstance) -> Vec<StatRow> {
    let ready = server.is_ready();
    let decode = server.metrics().avg_tps.filter(|_| ready);
    let prompt = server.metrics().avg_prompt_tps.filter(|_| ready);
    let prompt_tokens = server.metrics().prompt_tokens_total.filter(|_| ready);
    let predicted_tokens = server.metrics().predicted_tokens_total.filter(|_| ready);
    let read_seconds = server.metrics().prompt_seconds_total.filter(|_| ready);
    let generate_seconds = server.metrics().predicted_seconds_total.filter(|_| ready);

    vec![
        (true, "Average speed".to_string(), None),
        (
            false,
            "Decode".to_string(),
            decode.map(|value| format!("{value:.1} tok/s")),
        ),
        (
            false,
            "Prompt processing".to_string(),
            prompt.map(|value| format!("{value:.0} tok/s")),
        ),
        (true, "Totals since start".to_string(), None),
        (
            false,
            "Prompt tokens".to_string(),
            prompt_tokens.map(|value| format_count(value as u64)),
        ),
        (
            false,
            "Tokens written".to_string(),
            predicted_tokens.map(|value| format_count(value as u64)),
        ),
        (
            false,
            "Time reading".to_string(),
            read_seconds.map(format_secs),
        ),
        (
            false,
            "Time generating".to_string(),
            generate_seconds.map(format_secs),
        ),
        (
            false,
            "Uptime".to_string(),
            ready.then(|| format_duration(server.uptime())),
        ),
    ]
}

fn format_duration(duration: std::time::Duration) -> String {
    let secs = duration.as_secs();
    if secs >= 3600 {
        format!(
            "{:02}:{:02}:{:02}",
            secs / 3600,
            (secs % 3600) / 60,
            secs % 60
        )
    } else {
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}

fn format_secs(seconds: f64) -> String {
    if seconds < 60.0 {
        format!("{seconds:.1} s")
    } else if seconds < 3600.0 {
        format!("{:.1} min", seconds / 60.0)
    } else {
        format!("{:.1} h", seconds / 3600.0)
    }
}

fn format_count(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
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
    fn formats_context_as_k_tokens() {
        assert_eq!(format_context(8192), "8K");
        assert_eq!(format_context(16384), "16K");
        assert_eq!(format_context(12000), "11.7K");
    }

    #[test]
    fn single_gpu_prefers_live_vram() {
        assert_eq!(vram_used_for_display(Some(798), Some(7_100)), Some(7_100));
    }

    #[test]
    fn zero_live_vram_falls_back_to_device_list() {
        assert_eq!(vram_used_for_display(Some(798), Some(0)), Some(798));
    }

    #[test]
    fn missing_live_vram_falls_back_to_device_list() {
        assert_eq!(vram_used_for_display(Some(798), None), Some(798));
    }

    #[test]
    fn empty_sources_report_no_vram() {
        assert_eq!(vram_used_for_display(None, None), None);
    }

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

    #[test]
    fn shortens_cpu_names() {
        assert_eq!(
            short_cpu_name("AMD Ryzen 5 5600 6-Core Processor"),
            "AMD Ryzen 5 5600"
        );
        assert_eq!(
            short_cpu_name("AMD Ryzen 7 5800X 8-Core Processor"),
            "AMD Ryzen 7 5800X"
        );
        assert_eq!(
            short_cpu_name("Intel Core i7-12700K"),
            "Intel Core i7-12700K"
        );
    }
}
