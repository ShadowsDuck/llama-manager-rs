use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme, Sizable as _,
    alert::Alert,
    button::ButtonVariants as _,
    h_flex,
    v_flex,
};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::models::{ExecMode, Tab};
use crate::ui::theme::{bg_card, bg_input, border_subtle, sky_accent};
use crate::ui::{accent_badge, metric_box, surface_card, surface_header};

impl LlamaManagerApp {
    pub fn render_overview(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app_theme = cx.theme();
        let active_model_label: SharedString = self
            .local_models
            .iter()
            .find(|m| m.is_active)
            .map(|m| m.filename.clone())
            .unwrap_or_else(|| "None".into());
        let active_quant: SharedString = self
            .local_models
            .iter()
            .find(|m| m.is_active)
            .map(|m| m.quant.clone())
            .unwrap_or_else(|| "Select below".into());

        let port_text = self.port_input.read(cx).value().clone();
        let host_text = self.host_input.read(cx).value().clone();
        let endpoint = format!("{}:{}", host_text, port_text);
        let webui_host = if host_text.trim().is_empty() || host_text == "0.0.0.0" {
            "127.0.0.1".to_string()
        } else {
            host_text.to_string()
        };
        let webui_url = format!("http://{}:{}", webui_host, port_text);

        let gpu_layers_label: SharedString = match self.exec_mode {
            ExecMode::GpuOnly => "99 Layers".into(),
            ExecMode::CpuOnly => "0 Layers (CPU)".into(),
            ExecMode::Custom => format!("{} Layers", self.gpu_layers).into(),
        };

        let process_card = metric_box(
            "PROCESS STATE",
            if self.server_running { "Running" } else { "Idle" },
            if self.server_running {
                "llama-server active"
            } else {
                "Not running"
            },
            cx,
        );
        let model_card = metric_box("ACTIVE MODEL", active_model_label, active_quant, cx);
        let endpoint_card = metric_box(
            "ENDPOINT & PORT",
            endpoint.clone(),
            "OpenAI compatible API",
            cx,
        );
        let exec_card = v_flex()
            .flex_1()
            .w_0()
            .min_w_0()
            .min_h(px(148.))
            .p(px(14.))
            .gap(px(6.))
            .rounded(px(8.))
            .bg(bg_card())
            .border_1()
            .border_color(border_subtle())
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(app_theme.muted_foreground)
                            .child("EXECUTION MODE"),
                    )
                    .child(accent_badge(self.exec_mode.label())),
            )
            .child(
                div()
                    .text_sm()
                    .font_semibold()
                    .text_color(app_theme.foreground)
                    .child(gpu_layers_label),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(app_theme.muted_foreground)
                    .child(
                        crate::backend::release_mgr::variant_display_name(
                            &self.app_settings.active_backend,
                        )
                        .to_string(),
                    ),
            )
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .mt(px(4.))
                    .child(
                        crate::ui::btn("quick-gpu")
                            .small()
                            .label("GPU")
                            .icon(LucideIcon::Zap)
                            .when(self.exec_mode == ExecMode::GpuOnly, |b| b.primary())
                            .when(self.exec_mode != ExecMode::GpuOnly, |b| b.ghost())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.exec_mode = ExecMode::GpuOnly;
                                this.gpu_layers = 99;
                                this.ngl_slider.update(cx, |s, cx| s.set_value(99.0, window, cx));
                                cx.notify();
                            })),
                    )
                    .child(
                        crate::ui::btn("quick-cpu")
                            .small()
                            .label("CPU")
                            .icon(LucideIcon::Cpu)
                            .when(self.exec_mode == ExecMode::CpuOnly, |b| b.primary())
                            .when(self.exec_mode != ExecMode::CpuOnly, |b| b.ghost())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.exec_mode = ExecMode::CpuOnly;
                                this.gpu_layers = 0;
                                this.ngl_slider.update(cx, |s, cx| s.set_value(0.0, window, cx));
                                cx.notify();
                            })),
                    )
                    .child(
                        crate::ui::btn("quick-custom")
                            .small()
                            .label("Custom")
                            .icon(LucideIcon::SlidersHorizontal)
                            .when(self.exec_mode == ExecMode::Custom, |b| b.primary())
                            .when(self.exec_mode != ExecMode::Custom, |b| b.ghost())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.exec_mode = ExecMode::Custom;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .mt(px(2.))
                    .child(
                        crate::ui::btn("dash-config-backend")
                            .small()
                            .label("Config")
                            .icon(LucideIcon::Wrench)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab = Tab::Configuration;
                                cx.notify();
                            })),
                    ),
            );

        let is_compact = window.viewport_size().width < px(1140.);

        v_flex()
            .w_full()
            .min_w_0()
            .gap(px(16.))
            .child(if !self.backend_installed {
                Alert::warning(
                    "missing-backend",
                    "No llama.cpp runtime binary detected. Go to Releases to install CUDA or CPU builds.",
                )
                .into_any_element()
            } else if self.server_running {
                Alert::success(
                    "server-online",
                    format!(
                        "llama-server is running on http://{} with {}",
                        endpoint,
                        self.local_models
                            .iter()
                            .find(|m| m.is_active)
                            .map(|m| m.filename.as_ref())
                            .unwrap_or("None")
                    ),
                )
                .into_any_element()
            } else {
                let ver_label = self
                    .installed_versions
                    .iter()
                    .find(|v| v.active)
                    .or_else(|| self.installed_versions.first())
                    .map(|v| format!("{} {}", v.version, v.variant.to_uppercase()))
                    .unwrap_or_else(|| self.app_settings.active_backend.to_uppercase());
                Alert::info(
                    "server-ready",
                    format!("Runtime ready ({ver_label}). Select a model below and click Start."),
                )
                .into_any_element()
            })
            // 4 Metric Boxes (4 in a row on wide screens, 2x2 grid on narrow screens)
            .child(if is_compact {
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap(px(12.))
                    .child(h_flex().w_full().min_w_0().items_stretch().gap(px(12.)).child(process_card).child(model_card))
                    .child(h_flex().w_full().min_w_0().items_stretch().gap(px(12.)).child(endpoint_card).child(exec_card))
                    .into_any_element()
            } else {
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_stretch()
                    .gap(px(12.))
                    .child(process_card)
                    .child(model_card)
                    .child(endpoint_card)
                    .child(exec_card)
                    .into_any_element()
            })
            // Launch Controller Card
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Launch Controller",
                        "Select a local model and start the background llama-server process.",
                        LucideIcon::Play,
                        None,
                        cx,
                    ))
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .flex_wrap()
                            .items_end()
                            .gap(px(10.))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(220.))
                                    .gap(px(6.))
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .justify_between()
                                            .items_center()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_medium()
                                                    .text_color(app_theme.foreground)
                                                    .child("Model File (.gguf)"),
                                            )
                                            .child(
                                                crate::ui::btn("import-gguf-dash")
                                                    .small()
                                                    .label("Import GGUF...")
                                                    .icon(LucideIcon::FolderInput)
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.import_gguf_async(window, cx);
                                                    })),
                                            ),
                                    )
                                    .child(crate::ui::clean_select(&self.model_select, false, window, cx)),
                            )
                            .child(
                                v_flex()
                                    .w(px(110.))
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_medium()
                                            .text_color(app_theme.foreground)
                                            .child("Port"),
                                    )
                                    .child(crate::ui::clean_input(&self.port_input, window, cx)),
                            )
                            .child(
                                h_flex()
                                    .gap(px(8.))
                                    .child(if self.server_running {
                                        crate::ui::btn("dash-stop-btn")
                                            .danger()
                                            .label("Stop")
                                            .icon(LucideIcon::Square)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.stop_server(cx);
                                            }))
                                    } else {
                                        crate::ui::btn("dash-start-btn")
                                            .primary()
                                            .label("Start")
                                            .icon(LucideIcon::Play)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.start_server(cx);
                                            }))
                                    })
                                    .child(
                                        crate::ui::btn("dash-restart-btn")
                                            .label("Restart")
                                            .icon(LucideIcon::RotateCcw)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.restart_server(cx);
                                            })),
                                    ),
                            ),
                    )
                    // Collapsible Linked Models Drawer
                    .child(
                        v_flex()
                            .w_full()
                            .rounded(px(8.))
                            .bg(bg_input())
                            .border_1()
                            .border_color(border_subtle())
                            .child(
                                h_flex()
                                    .id("linked-models-toggle")
                                    .w_full()
                                    .px(px(12.))
                                    .py(px(8.))
                                    .justify_between()
                                    .items_center()
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.overview_linked_open = !this.overview_linked_open;
                                        cx.notify();
                                    }))
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(
                                                gpui_kit::component::Icon::new(
                                                    if self.overview_linked_open {
                                                        LucideIcon::ChevronDown
                                                    } else {
                                                        LucideIcon::ChevronRight
                                                    },
                                                )
                                                .small(),
                                            )
                                            .child(
                                                gpui_kit::component::Icon::new(LucideIcon::Layers)
                                                    .small()
                                                    .text_color(sky_accent()),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_medium()
                                                    .text_color(app_theme.foreground)
                                                    .child("Vision Projector, Drafter (MTP), & LoRA Adapters"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(app_theme.muted_foreground)
                                            .child("None active"),
                                    ),
                            )
                            .when(self.overview_linked_open, |container| {
                                container.child(
                                    v_flex()
                                        .w_full()
                                        .p(px(12.))
                                        .gap(px(10.))
                                        .border_t_1()
                                        .border_color(border_subtle())
                                        .child(
                                            h_flex()
                                                .w_full()
                                                .gap(px(8.))
                                                .items_center()
                                                .child(
                                                    div()
                                                        .w(px(170.))
                                                        .text_xs()
                                                        .text_color(app_theme.muted_foreground)
                                                        .child("Vision (--mmproj)"),
                                                )
                                                .child(div().flex_1().child(crate::ui::clean_input(&self.mmproj_input, window, cx)))
                                                .child(
                                                    crate::ui::btn("browse-mmproj")
                                                        .label("Link...")
                                                        .icon(LucideIcon::FolderInput)
                                                        .on_click(cx.listener(|this, _, window, cx| {
                                                            let target = this.mmproj_input.clone();
                                                            this.link_file_dialog("Select Vision Projector (mmproj)", target, window, cx);
                                                        })),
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
                                                        .text_color(app_theme.muted_foreground)
                                                        .child("Drafter (--model-draft)"),
                                                )
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .child(crate::ui::clean_input(&self.draft_model_input, window, cx)),
                                                )
                                                .child(
                                                    crate::ui::btn("browse-draft")
                                                        .label("Link...")
                                                        .icon(LucideIcon::FolderInput)
                                                        .on_click(cx.listener(|this, _, window, cx| {
                                                            let target = this.draft_model_input.clone();
                                                            this.link_file_dialog("Select Drafter GGUF", target, window, cx);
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
                                                    div()
                                                        .text_xs()
                                                        .text_color(app_theme.muted_foreground)
                                                        .child("LoRA Adapters (--lora): None attached"),
                                                )
                                                .child(
                                                    crate::ui::btn("add-lora-overview")
                                                        .small()
                                                        .label("Add LoRA")
                                                        .icon(LucideIcon::Plus),
                                                ),
                                        ),
                                )
                            }),
                    ),
            )
            // llama.cpp WebUI Launcher Card
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "llama.cpp WebUI",
                        "Open the built-in chat interface served by the running llama-server.",
                        LucideIcon::Globe,
                        None,
                        cx,
                    ))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap(px(10.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .text_color(app_theme.muted_foreground)
                                    .child(if self.server_running {
                                        webui_url
                                    } else {
                                        "Start the server to enable this button.".to_string()
                                    }),
                            )
                            .child(
                                crate::ui::btn_disableable("open-webui", !self.server_running)
                                    .primary()
                                    .label("Open WebUI")
                                    .icon(LucideIcon::ExternalLink)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_webui(cx);
                                    })),
                            ),
                    ),
            )
    }
}
