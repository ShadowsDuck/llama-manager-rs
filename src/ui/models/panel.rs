use std::path::Path;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Icon, Selectable as _, Sizable as _,
    button::{ButtonGroup, ButtonVariants as _},
    h_flex,
    scroll::ScrollableElement as _,
    slider::Slider,
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::{
    AnyElement, AnyView, App, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::LlamaManagerApp;
use crate::backend::log_parse::{estimate_memory, format_bytes};
use crate::models::{ExecMode, Tab};
use crate::ui::theme::{
    RADIUS_BAR_TRACK, RADIUS_FIELD, accent, bg_card, bg_input, border_input, border_subtle,
    negative_text, primary, raised, step, text_muted, text_primary, text_secondary, warning,
};
use crate::ui::{
    accent_badge, clean_input_disableable, clean_input_validated, clean_select_disableable,
    clean_switch_disableable, clean_textarea_validated,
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
    pub(super) fn render_model_panel(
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

        let Some(model) = self.selected_model().cloned() else {
            return panel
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
                        panel_group(label, rows, cx)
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
}

fn bytes_or_dash(bytes: Option<u64>) -> String {
    match bytes {
        Some(value) => format_bytes(value),
        None => "—".to_string(),
    }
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

pub(super) fn build_hint_tooltip(hint: SharedString, window: &mut Window, cx: &mut App) -> AnyView {
    Tooltip::element(move |_, _| div().w(px(228.)).child(hint.clone()))
        .ml(px(-20.))
        .max_w(px(260.))
        .build(window, cx)
}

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
    cx: &mut Context<LlamaManagerApp>,
) -> gpui_kit::Div {
    let muted = cx.theme().muted_foreground;
    v_flex()
        .w_full()
        .min_w_0()
        .pt(px(8.))
        .child(
            div()
                .id(format!("panel-group:{label}"))
                .role(Role::Heading)
                .aria_label(label)
                .test_support()
                .w_full()
                .px(px(8.))
                .py(px(5.))
                .text_xs()
                .font_semibold()
                .text_color(muted.opacity(0.85))
                .child(label),
        )
        .children(rows)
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
