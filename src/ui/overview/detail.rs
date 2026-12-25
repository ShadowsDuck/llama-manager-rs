use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Sizable as _, button::ButtonVariants as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px, relative,
};

use crate::LlamaManagerApp;
use crate::backend::log_parse::format_bytes;
use crate::backend::server::{self, ServerInstance};
use crate::ui::theme;

use super::{chip, format_context, live_dot};

impl LlamaManagerApp {
    pub(super) fn render_detail(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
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

    pub(super) fn render_stats_strip(&mut self, _cx: &mut Context<Self>) -> gpui_kit::Div {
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
pub(super) fn vram_used_for_display(list_used: Option<u64>, live_used: Option<u64>) -> Option<u64> {
    live_used.filter(|used| *used > 0).or(list_used)
}

type StatRow = (bool, String, Option<String>);

pub(super) fn stats_rows(server: &ServerInstance) -> Vec<StatRow> {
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

pub(super) fn format_count(value: u64) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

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
