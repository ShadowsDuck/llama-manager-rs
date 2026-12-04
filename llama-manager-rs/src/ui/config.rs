use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable as _,
    button::ButtonVariants as _,
    checkbox::Checkbox,
    h_flex,
    slider::Slider,
    v_flex,
};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::models::ExecMode;
use crate::ui::theme::{bg_input, border_subtle, sky_accent};
use crate::ui::{accent_badge, surface_card, surface_header};

impl LlamaManagerApp {
    pub fn render_config(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let flash_sw = crate::ui::clean_switch(
            "cfg-flash-attn-sw",
            self.flash_attention,
            cx.listener(|this, checked, _, cx| {
                this.flash_attention = *checked;
                cx.notify();
            }),
            window,
            cx,
        );
        let router_sw = crate::ui::clean_switch(
            "cfg-router-mode-sw",
            self.router_mode,
            cx.listener(|this, checked, _, cx| {
                this.router_mode = *checked;
                cx.notify();
            }),
            window,
            cx,
        );
        let theme = cx.theme();
        let ctx_presets: [(&str, &str); 7] = [
            ("2K", "2048"),
            ("4K", "4096"),
            ("8K", "8192"),
            ("16K", "16384"),
            ("32K", "32768"),
            ("64K", "65536"),
            ("128K", "131072"),
        ];
        let max_pred_presets: [(&str, &str); 6] = [
            ("Unlimited", "-1"),
            ("512", "512"),
            ("1K", "1024"),
            ("2K", "2048"),
            ("4K", "4096"),
            ("8K", "8192"),
        ];
        let ngl_presets: [(&str, u32); 5] = [
            ("CPU Only (0)", 0),
            ("25% Offload", 25),
            ("50% Offload", 50),
            ("75% Offload", 75),
            ("GPU Only (Max)", 99),
        ];

        let current_ctx = self.context_input.read(cx).value().clone();
        let current_max_pred = self.max_predict_input.read(cx).value().clone();

        v_flex().w_full().min_w_0().gap(px(16.)).child(
            surface_card(cx)
                .child(surface_header(
                    "Server & Model Parameters",
                    "Model-specific runtime parameters saved to individual .json configuration files.",
                    LucideIcon::SlidersHorizontal,
                    Some(
                        h_flex()
                            .flex_wrap()
                            .gap(px(8.))
                            .items_center()
                            .child(
                                crate::ui::btn("cfg-autodetect-top")
                                    .small()
                                    .label("Auto-Detect from GGUF")
                                    .icon(LucideIcon::Sparkles)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.auto_detect_active_gguf(window, cx);
                                    })),
                            )
                            .child(accent_badge("Default Config"))
                            .into_any_element(),
                    ),
                    cx,
                ))
                // Host & Port
                .child(
                    h_flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(12.))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(6.))
                                .child(div().text_xs().font_medium().child("Host Binding"))
                                .child(crate::ui::clean_input(&self.host_input, window, cx))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Use 127.0.0.1 for local isolation, or 0.0.0.0 to allow LAN requests."),
                                ),
                        )
                        .child(
                            v_flex()
                                .w(px(160.))
                                .gap(px(6.))
                                .child(div().text_xs().font_medium().child("Port"))
                                .child(crate::ui::clean_input(&self.port_input, window, cx))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Default: 8080"),
                                ),
                        ),
                )
                // Execution Mode & Acceleration
                .child(
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(8.))
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .items_center()
                                .child(div().text_xs().font_medium().child("Execution Mode & Acceleration"))
                                .child(accent_badge(self.exec_mode.label())),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .min_w_0()
                                .items_stretch()
                                .gap(px(8.))
                                .child(exec_mode_card(
                                    "cfg-mode-gpu",
                                    "Only GPU",
                                    "Offload all layers to GPU VRAM for maximum speed",
                                    LucideIcon::Zap,
                                    self.exec_mode == ExecMode::GpuOnly,
                                    cx,
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.exec_mode = ExecMode::GpuOnly;
                                    this.gpu_layers = 99;
                                    this.ngl_slider.update(cx, |s, cx| s.set_value(99.0, window, cx));
                                    cx.notify();
                                })))
                                .child(exec_mode_card(
                                    "cfg-mode-cpu",
                                    "Only CPU",
                                    "100% host CPU threads, zero GPU VRAM allocation (--device none)",
                                    LucideIcon::Cpu,
                                    self.exec_mode == ExecMode::CpuOnly,
                                    cx,
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.exec_mode = ExecMode::CpuOnly;
                                    this.gpu_layers = 0;
                                    this.ngl_slider.update(cx, |s, cx| s.set_value(0.0, window, cx));
                                    cx.notify();
                                })))
                                .child(exec_mode_card(
                                    "cfg-mode-custom",
                                    "Custom / Hybrid",
                                    "Split layers between GPU VRAM and CPU RAM",
                                    LucideIcon::SlidersHorizontal,
                                    self.exec_mode == ExecMode::Custom,
                                    cx,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.exec_mode = ExecMode::Custom;
                                    cx.notify();
                                }))),
                        )
                        // GPU Offload Layers Slider + Presets
                        .child(
                            v_flex()
                                .w_full()
                                .gap(px(8.))
                                .mt(px(4.))
                                .child(
                                    h_flex()
                                        .w_full()
                                        .justify_between()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_medium()
                                                .child("GPU Offload Layers (-ngl)"),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_family("Consolas")
                                                .font_semibold()
                                                .text_color(sky_accent())
                                                .child(if self.gpu_layers >= 99 {
                                                    "99 (All Layers)".to_string()
                                                } else {
                                                    self.gpu_layers.to_string()
                                                }),
                                        ),
                                )
                                .child(Slider::new(&self.ngl_slider))
                                .child(
                                    h_flex()
                                        .flex_wrap()
                                        .gap(px(6.))
                                        .children(ngl_presets.into_iter().enumerate().map(|(i, (label, layers))| {
                                            let active = self.gpu_layers == layers;
                                            preset_pill(("ngl-pill", i), label, active, cx).on_click(
                                                cx.listener(move |this, _, window, cx| {
                                                    this.gpu_layers = layers;
                                                    this.exec_mode = if layers == 0 {
                                                        ExecMode::CpuOnly
                                                    } else if layers >= 99 {
                                                        ExecMode::GpuOnly
                                                    } else {
                                                        ExecMode::Custom
                                                    };
                                                    this.ngl_slider.update(cx, |s, cx| {
                                                        s.set_value(layers as f32, window, cx);
                                                    });
                                                    cx.notify();
                                                }),
                                            )
                                        })),
                                ),
                        ),
                )
                // Context Size & Max Predict
                .child(
                    h_flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(12.))
                        .items_start()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(6.))
                                .child(div().text_xs().font_medium().child("Context Size (-c)"))
                                .child(crate::ui::clean_input(&self.context_input, window, cx))
                                .child(
                                    h_flex().flex_wrap().gap(px(4.)).children(
                                        ctx_presets.into_iter().enumerate().map(|(i, (label, val))| {
                                            let active = current_ctx == val;
                                            preset_pill(("ctx-pill", i), label, active, cx).on_click(
                                                cx.listener(move |this, _, window, cx| {
                                                    this.context_input.update(cx, |s, cx| {
                                                        s.set_value(val, window, cx);
                                                    });
                                                    cx.notify();
                                                }),
                                            )
                                        }),
                                    ),
                                ),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(6.))
                                .child(
                                    h_flex()
                                        .w_full()
                                        .justify_between()
                                        .child(div().text_xs().font_medium().child("Max Tokens (-n / max_tokens)"))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.muted_foreground)
                                                .child("-1 = Unlimited"),
                                        ),
                                )
                                .child(crate::ui::clean_input(&self.max_predict_input, window, cx))
                                .child(
                                    h_flex().flex_wrap().gap(px(4.)).children(
                                        max_pred_presets.into_iter().enumerate().map(|(i, (label, val))| {
                                            let active = current_max_pred == val;
                                            preset_pill(("max-pred-pill", i), label, active, cx).on_click(
                                                cx.listener(move |this, _, window, cx| {
                                                    this.max_predict_input.update(cx, |s, cx| {
                                                        s.set_value(val, window, cx);
                                                    });
                                                    cx.notify();
                                                }),
                                            )
                                        }),
                                    ),
                                ),
                        ),
                )
                // CPU Threads Slider
                .child(
                    v_flex()
                        .w_full()
                        .gap(px(6.))
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .items_center()
                                .child(div().text_xs().font_medium().child("CPU Threads (-t)"))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_family("Consolas")
                                        .font_semibold()
                                        .text_color(sky_accent())
                                        .child(self.cpu_threads.to_string()),
                                ),
                        )
                        .child(Slider::new(&self.threads_slider)),
                )
                // Flash Attention & Router Mode Toggle Cards
                .child(
                    toggle_row_card(
                        "Flash Attention (-fa)",
                        "Reduces VRAM consumption and increases prompt processing speed on supported GPUs",
                        flash_sw,
                        cx,
                    ),
                )
                .child(
                    toggle_row_card(
                        "Router Mode (--models-path)",
                        "Dynamically serves all models in your models directory without server reboots.",
                        router_sw,
                        cx,
                    ),
                )
                // Linked Assets: per-model projector, draft model, and LoRA adapters
                .child(
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(8.))
                        .p(px(12.))
                        .rounded(px(8.))
                        .bg(bg_input())
                        .border_1()
                        .border_color(border_subtle())
                        .child(section_title(
                            "LINKED ASSETS (--MMPROJ, -MD, --LORA)",
                            theme.muted_foreground,
                        ))
                        .child(
                            h_flex()
                                .w_full()
                                .gap(px(8.))
                                .items_center()
                                .child(
                                    div()
                                        .w(px(170.))
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Vision Projector (--mmproj)"),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(crate::ui::clean_input(&self.mmproj_input, window, cx)),
                                )
                                .child(
                                    crate::ui::btn("cfg-browse-mmproj")
                                        .small()
                                        .label("Link...")
                                        .icon(LucideIcon::FolderInput)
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
                                .child(
                                    crate::ui::btn("cfg-clear-mmproj")
                                        .small()
                                        .label("Clear")
                                        .icon(LucideIcon::X)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.mmproj_input.update(cx, |inp, cx| {
                                                inp.set_value("", window, cx);
                                            });
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(
                                    "Auto-detected from the model's folder. Clear, then Save Configuration to keep it empty for this model.",
                                ),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .gap(px(8.))
                                .items_center()
                                .child(
                                    div()
                                        .w(px(170.))
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Draft Model (-md)"),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(crate::ui::clean_input(&self.draft_model_input, window, cx)),
                                )
                                .child(
                                    crate::ui::btn("cfg-browse-draft")
                                        .small()
                                        .label("Link...")
                                        .icon(LucideIcon::FolderInput)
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
                                    crate::ui::btn("cfg-clear-draft")
                                        .small()
                                        .label("Clear")
                                        .icon(LucideIcon::X)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.draft_model_input.update(cx, |inp, cx| {
                                                inp.set_value("", window, cx);
                                            });
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .items_center()
                                .pt(px(6.))
                                .border_t_1()
                                .border_color(border_subtle())
                                .child(
                                    v_flex()
                                        .gap(px(2.))
                                        .child(section_title(
                                            "LORA ADAPTERS (--LORA)",
                                            theme.muted_foreground,
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.muted_foreground)
                                                .child(
                                                    "Attach fine-tuned LoRA adapters in GGUF format (0.00 - 2.00x).",
                                                ),
                                        ),
                                )
                                .child(
                                    crate::ui::btn("add-lora-cfg")
                                        .small()
                                        .label("Add LoRA Adapter...")
                                        .icon(LucideIcon::Plus),
                                ),
                        ),
                )
                // Collapsible Advanced Parameters Accordion (ALL 6 SECTIONS)
                .child(
                    v_flex()
                        .w_full()
                        .rounded(px(8.))
                        .bg(bg_input())
                        .border_1()
                        .border_color(border_subtle())
                        .child(
                            h_flex()
                                .id("adv-params-toggle")
                                .w_full()
                                .px(px(12.))
                                .py(px(10.))
                                .justify_between()
                                .items_center()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.config_adv_open = !this.config_adv_open;
                                    cx.notify();
                                }))
                                .child(
                                    h_flex()
                                        .gap(px(8.))
                                        .items_center()
                                        .child(
                                            Icon::new(if self.config_adv_open {
                                                LucideIcon::ChevronDown
                                            } else {
                                                LucideIcon::ChevronRight
                                            })
                                            .small(),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .child("Advanced Model & Sampling Parameters"),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Sampling, Cache, Parallelism, RoPE, Reasoning & LoRA"),
                                ),
                        )
                        .when(self.config_adv_open, |acc| {
                            acc.child(
                                v_flex()
                                    .w_full()
                                    .p(px(14.))
                                    .gap(px(14.))
                                    .border_t_1()
                                    .border_color(border_subtle())
                                    // 1. Sampling & Generation
                                    .child(section_title("SAMPLING & GENERATION", theme.muted_foreground))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .gap(px(10.))
                                            .child(labeled_input("Temperature (--temp)", &self.temp_input, window, cx))
                                            .child(labeled_input("Top-P (--top-p)", &self.top_p_input, window, cx))
                                            .child(labeled_input("Top-K (--top-k)", &self.top_k_input, window, cx))
                                            .child(labeled_input("Min-P (--min-p)", &self.min_p_input, window, cx))
                                            .child(labeled_input("Typical P (--typical)", &self.typical_input, window, cx)),
                                    )
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .gap(px(10.))
                                            .child(labeled_input("Repeat Penalty", &self.repeat_penalty_input, window, cx))
                                            .child(labeled_input("Repeat Last N", &self.repeat_last_n_input, window, cx))
                                            .child(labeled_input("Presence Penalty", &self.presence_penalty_input, window, cx))
                                            .child(labeled_input("Frequency Penalty", &self.frequency_penalty_input, window, cx))
                                            .child(labeled_input("Seed (--seed)", &self.seed_input, window, cx)),
                                    )
                                    // 2. Memory & KV Cache
                                    .child(section_title("MEMORY & KV CACHE", theme.muted_foreground))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .gap(px(10.))
                                            .child(labeled_input("Batch Size (-b)", &self.batch_input, window, cx))
                                            .child(labeled_input("Micro-batch (-ub)", &self.micro_batch_input, window, cx))
                                            .child(labeled_select("Cache Type K", &self.cache_k_select, window, cx))
                                            .child(labeled_select("Cache Type V", &self.cache_v_select, window, cx)),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_wrap()
                                            .gap(px(16.))
                                            .child(
                                                Checkbox::new("cfg-mlock")
                                                    .label("Lock Memory in RAM (--mlock)")
                                                    .checked(self.mlock)
                                                    .on_click(cx.listener(|this, checked, _, cx| {
                                                        this.mlock = *checked;
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                Checkbox::new("cfg-no-mmap")
                                                    .label("Disable Memory Mapping (--no-mmap)")
                                                    .checked(self.no_mmap)
                                                    .on_click(cx.listener(|this, checked, _, cx| {
                                                        this.no_mmap = *checked;
                                                        cx.notify();
                                                    })),
                                            ),
                                    )
                                    // 3. Concurrency & Server Engine
                                    .child(section_title("CONCURRENCY & SERVER ENGINE", theme.muted_foreground))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .gap(px(10.))
                                            .child(labeled_input("Parallel Slots (-np)", &self.parallel_slots_input, window, cx))
                                            .child(labeled_input("HTTP Server Threads", &self.threads_http_input, window, cx))
                                            .child(labeled_input("Batch Threads (-tb)", &self.threads_batch_input, window, cx)),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_wrap()
                                            .gap(px(16.))
                                            .child(
                                                Checkbox::new("cfg-cont-batching")
                                                    .label("Continuous Batching (-cb)")
                                                    .checked(self.cont_batching)
                                                    .on_click(cx.listener(|this, checked, _, cx| {
                                                        this.cont_batching = *checked;
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                Checkbox::new("cfg-embedding")
                                                    .label("Enable Embeddings Endpoint (--embedding)")
                                                    .checked(self.enable_embedding)
                                                    .on_click(cx.listener(|this, checked, _, cx| {
                                                        this.enable_embedding = *checked;
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                Checkbox::new("cfg-metrics")
                                                    .label("Prometheus Metrics (--metrics)")
                                                    .checked(self.enable_metrics)
                                                    .on_click(cx.listener(|this, checked, _, cx| {
                                                        this.enable_metrics = *checked;
                                                        cx.notify();
                                                    })),
                                            ),
                                    )
                                    // 4. Context Scaling (RoPE) & Multi-GPU
                                    .child(section_title("CONTEXT SCALING (ROPE) & MULTI-GPU", theme.muted_foreground))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .gap(px(10.))
                                            .child(labeled_select("RoPE Scaling Mode", &self.rope_scaling_select, window, cx))
                                            .child(labeled_input("RoPE Scale Factor", &self.rope_scale_input, window, cx))
                                            .child(labeled_input("RoPE Base Frequency", &self.rope_freq_base_input, window, cx))
                                            .child(labeled_input("Main GPU Index", &self.main_gpu_input, window, cx))
                                            .child(labeled_select("Multi-GPU Split Mode", &self.split_mode_select, window, cx)),
                                    )
                                    // 5. Reasoning & Thinking Models
                                    .child(section_title(
                                        "REASONING & THINKING MODELS (DEEPSEEK-R1, QWQ, ETC.)",
                                        theme.muted_foreground,
                                    ))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .gap(px(10.))
                                            .items_end()
                                            .child(labeled_select("Reasoning Format (--reasoning-format)", &self.reasoning_format_select, window, cx))
                                            .child(labeled_select("Default Effort (--reasoning-effort)", &self.reasoning_effort_select, window, cx))
                                            .child(
                                                div().flex_1().pb(px(6.)).child(
                                                    Checkbox::new("cfg-jinja")
                                                        .label("Jinja Template Engine (--jinja)")
                                                        .checked(self.enable_jinja)
                                                        .on_click(cx.listener(|this, checked, _, cx| {
                                                            this.enable_jinja = *checked;
                                                            cx.notify();
                                                        })),
                                                ),
                                            ),
                                    )
                            )
                        }),
                )
                // Additional CLI Arguments + Save
                .child(
                    v_flex()
                        .w_full()
                        .gap(px(6.))
                        .child(div().text_xs().font_medium().child("Additional CLI Arguments"))
                        .child(crate::ui::clean_input(&self.extra_args_input, window, cx)),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(10.))
                        .items_center()
                        .child(
                            crate::ui::btn("save-cfg-btn")
                                .primary()
                                .label("Save Configuration")
                                .icon(LucideIcon::CircleCheck)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.save_current_model_config(cx);
                                })),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("Saves to this model's personal .json configuration file."),
                        ),
                ),
        )
    }
}

fn section_title(title: &'static str, color: gpui_kit::Hsla) -> gpui_kit::Div {
    div()
        .text_xs()
        .font_semibold()
        .text_color(color)
        .child(title)
}

fn preset_pill(
    id: (&'static str, usize),
    label: &'static str,
    active: bool,
    cx: &gpui_kit::App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let sky = sky_accent();
    let theme = cx.theme();
    div()
        .id(id)
        .px(px(10.))
        .py(px(4.))
        .rounded(px(6.))
        .cursor_pointer()
        .text_xs()
        .font_medium()
        .border_1()
        .border_color(if active { sky } else { border_subtle() })
        .bg(if active {
            sky.opacity(0.16)
        } else {
            bg_input()
        })
        .text_color(if active { sky } else { theme.muted_foreground })
        .child(label)
}

fn exec_mode_card(
    id: &'static str,
    title: &'static str,
    desc: &'static str,
    icon: LucideIcon,
    active: bool,
    cx: &gpui_kit::App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let theme = cx.theme();
    let sky = sky_accent();
    v_flex()
        .id(id)
        .flex_1()
        .w_0()
        .min_w_0()
        .min_h(px(82.))
        .p(px(12.))
        .gap(px(4.))
        .rounded(px(8.))
        .cursor_pointer()
        .border_1()
        .border_color(if active { sky } else { border_subtle() })
        .bg(if active { sky.opacity(0.10) } else { bg_input() })
        .child(
            h_flex()
                .gap(px(6.))
                .items_center()
                .child(
                    Icon::new(icon)
                        .small()
                        .text_color(if active { sky } else { theme.muted_foreground }),
                )
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(if active { sky } else { theme.foreground })
                        .child(title),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(desc),
        )
}

fn toggle_row_card(
    title: &'static str,
    desc: &'static str,
    control: impl IntoElement,
    cx: &gpui_kit::App,
) -> gpui_kit::Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .p(px(12.))
        .justify_between()
        .items_center()
        .gap(px(12.))
        .rounded(px(8.))
        .bg(bg_input())
        .border_1()
        .border_color(border_subtle())
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(div().text_xs().font_semibold().child(title))
                .child(div().text_xs().text_color(theme.muted_foreground).child(desc)),
        )
        .child(control)
}

fn labeled_input(
    label: impl Into<SharedString>,
    state: &gpui_kit::Entity<gpui_kit::component::input::InputState>,
    window: &Window,
    cx: &gpui_kit::App,
) -> gpui_kit::Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(4.))
        .child(div().text_xs().child(label.into()))
        .child(crate::ui::clean_input(state, window, cx))
}

fn labeled_select(
    label: impl Into<SharedString>,
    state: &gpui_kit::Entity<
        gpui_kit::component::select::SelectState<gpui_kit::component::select::SearchableVec<SharedString>>,
    >,
    window: &Window,
    cx: &gpui_kit::App,
) -> gpui_kit::Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(4.))
        .child(div().text_xs().child(label.into()))
        .child(crate::ui::clean_select(state, false, window, cx))
}
