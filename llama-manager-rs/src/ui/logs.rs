use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable as _, h_flex, scroll::ScrollableElement as _, v_flex,
};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div, px,
};

use crate::LlamaManagerApp;

#[derive(Clone, Copy)]
enum LogPane {
    App,
    Server,
}

impl LlamaManagerApp {
    pub fn render_logs(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected_id = self.selected_instance;
        let selected_name = self
            .selected()
            .map(|server| server.short_name.clone())
            .unwrap_or_default();
        let server_lines: Vec<SharedString> = match self.selected() {
            Some(server) => server
                .runtime
                .logs
                .lock()
                .map(|logs| {
                    logs.iter()
                        .map(|line| SharedString::from(line.clone()))
                        .collect()
                })
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let server_title: SharedString = if selected_name.is_empty() {
            "llama-server process output".into()
        } else {
            format!("llama-server · {selected_name}").into()
        };
        let server_empty: SharedString = if selected_id.is_some() {
            "Waiting for llama-server output...".into()
        } else {
            "No runtime is loaded. Start a model on the Overview page.".into()
        };

        v_flex()
            .w_full()
            .h_full()
            .gap(px(14.))
            .child(self.render_console_card(
                "app-logs",
                "Llama Manager".into(),
                self.console_logs.clone(),
                "No application messages yet.".into(),
                LogPane::App,
                cx,
            ))
            .child(self.render_console_card(
                "server-logs",
                server_title,
                server_lines,
                server_empty,
                LogPane::Server,
                cx,
            ))
    }

    fn render_console_card(
        &self,
        id: &'static str,
        title: SharedString,
        lines: Vec<SharedString>,
        empty: SharedString,
        buffer: LogPane,
        cx: &mut Context<Self>,
    ) -> gpui_kit::Div {
        let theme = cx.theme();
        let copy_text = lines.join("\n");
        let body_lines = if lines.is_empty() { vec![empty] } else { lines };

        v_flex()
            .flex_1()
            .w_full()
            .min_h_0()
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .overflow_hidden()
            .child(
                h_flex()
                    .w_full()
                    .px(px(14.))
                    .py(px(10.))
                    .justify_between()
                    .items_center()
                    .bg(theme.secondary.opacity(0.5))
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                Icon::new(LucideIcon::Terminal)
                                    .small()
                                    .text_color(theme.primary),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(theme.foreground)
                                    .child(title),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(
                                crate::ui::btn(format!("{id}-copy"))
                                    .xsmall()
                                    .label("Copy")
                                    .icon(LucideIcon::Copy)
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            copy_text.clone(),
                                        ));
                                    })),
                            )
                            .child(
                                crate::ui::btn(format!("{id}-clear"))
                                    .xsmall()
                                    .label("Clear")
                                    .icon(LucideIcon::Trash)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        match buffer {
                                            LogPane::App => this.console_logs.clear(),
                                            LogPane::Server => {
                                                if let Some(server) = this.selected_mut() {
                                                    server.runtime.clear_logs();
                                                }
                                            }
                                        }
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .id(format!("{id}-body"))
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .p(px(14.))
                    .gap(px(4.))
                    .overflow_y_scrollbar()
                    .id(format!("{id}-scroll"))
                    .font_family("Consolas")
                    .text_xs()
                    .children(body_lines.into_iter().map(|line| {
                        let color = if line.contains("[error]") || line.contains("[warn]") {
                            theme.warning
                        } else if line.contains("[info]") {
                            theme.foreground
                        } else {
                            theme.muted_foreground
                        };
                        div().text_color(color).child(line)
                    })),
            )
    }
}
