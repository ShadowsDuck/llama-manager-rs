use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable as _, h_flex, scroll::ScrollableElement as _, v_flex,
};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};

use crate::LlamaManagerApp;

impl LlamaManagerApp {
    pub fn render_logs(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        v_flex()
            .w_full()
            .h_full()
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
                            .child(Icon::new(LucideIcon::Terminal).small().text_color(theme.primary))
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(theme.foreground)
                                    .child("llama-server process output"),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(
                                crate::ui::btn("copy-logs-btn")
                                    .xsmall()
                                    .label("Copy")
                                    .icon(LucideIcon::Copy)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let joined = this.console_logs.join("\n");
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(joined));
                                    })),
                            )
                            .child(
                                crate::ui::btn("clear-logs-btn")
                                    .xsmall()
                                    .label("Clear")
                                    .icon(LucideIcon::Trash)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.console_logs.clear();
                                        this.console_logs.push(
                                            "Process console cleared. Logs will stream here once the server starts."
                                                .into(),
                                        );
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .id("console-log-body")
                    .flex_1()
                    .w_full()
                    .p(px(14.))
                    .gap(px(4.))
                    .overflow_y_scrollbar()
                    .font_family("Consolas")
                    .text_xs()
                    .children(self.console_logs.iter().map(|line| {
                        let color = if line.contains("[error]") || line.contains("[warn]") {
                            theme.warning
                        } else if line.contains("[info]") {
                            theme.foreground
                        } else {
                            theme.muted_foreground
                        };
                        div().text_color(color).child(line.clone())
                    })),
            )
    }
}
