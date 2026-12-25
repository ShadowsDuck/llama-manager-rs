use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{Disableable as _, button::ButtonVariants as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, Context, ElementId, InteractiveElement as _,
    IntoElement, ParentElement as _, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, ease_in_out, px,
};
use std::time::Duration;

use crate::LlamaManagerApp;
use crate::backend::log_parse::format_bytes;
use crate::ui::theme;

mod chart;
mod detail;
mod logs;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_context_as_k_tokens() {
        assert_eq!(format_context(8192), "8K");
        assert_eq!(format_context(16384), "16K");
        assert_eq!(format_context(12000), "11.7K");
    }
}
