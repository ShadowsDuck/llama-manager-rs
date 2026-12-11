use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, Switch as BaseSwitch, SwitchThumb, SwitchTrack, spring};
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Icon, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputState, Textarea, TextareaState},
    progress::Progress,
    select::{SearchableVec, Select, SelectState},
    tag::Tag,
    v_flex,
};
use gpui_kit::{
    AnyElement, App, BoxShadow, DefiniteLength, Div, ElementId, Entity, Focusable as _,
    InteractiveElement as _, MouseButton, ParentElement as _, SharedString, Styled as _, Window,
    div, point, prelude::FluentBuilder as _, px, rgb,
};

pub mod logs;
pub mod models;
pub mod overview;
pub mod releases;
pub mod settings;
pub mod theme;

pub fn surface_card(_cx: &App) -> Div {
    v_flex()
        .w_full()
        .min_w_0()
        .p(px(18.))
        .gap(px(14.))
        .rounded(px(10.))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
}

pub fn surface_header(
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    icon: gpui_kit::assets::IconName,
    right: Option<AnyElement>,
    cx: &App,
) -> Div {
    let app_theme = cx.theme();
    h_flex()
        .w_full()
        .min_w_0()
        .flex_wrap()
        .justify_between()
        .items_start()
        .gap(px(12.))
        .child(
            v_flex()
                .flex_1()
                .min_w(px(220.))
                .gap(px(3.))
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(8.))
                        .child(Icon::new(icon).small().text_color(theme::text_primary()))
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(app_theme.foreground)
                                .child(title.into()),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(app_theme.muted_foreground)
                        .child(desc.into()),
                ),
        )
        .when_some(right, |this, el| this.child(el))
}

pub fn metric_box(
    meta: impl Into<SharedString>,
    value: impl Into<SharedString>,
    sub: impl Into<SharedString>,
    cx: &App,
) -> Div {
    let app_theme = cx.theme();
    v_flex()
        .flex_1()
        .w_0()
        .min_w_0()
        .min_h(px(148.))
        .p(px(14.))
        .gap(px(4.))
        .rounded(px(8.))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(app_theme.muted_foreground)
                .child(meta.into()),
        )
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(app_theme.foreground)
                .truncate()
                .child(value.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(app_theme.muted_foreground)
                .truncate()
                .child(sub.into()),
        )
}

pub fn accent_badge(label: impl Into<SharedString>) -> Tag {
    let solid = theme::primary();
    Tag::custom(solid.opacity(0.12), solid, solid.opacity(0.28))
        .small()
        .child(label.into())
}

pub fn success_badge(label: impl Into<SharedString>) -> Tag {
    let green: gpui_kit::Hsla = rgb(0x10B981).into();
    Tag::custom(
        green.opacity(0.16),
        rgb(0x34D399).into(),
        green.opacity(0.4),
    )
    .small()
    .child(label.into())
}

pub fn neutral_badge(label: impl Into<SharedString>) -> Tag {
    Tag::custom(
        rgb(0x333333).into(),
        rgb(0xE4E4E4).into(),
        rgb(0x3F3F46).into(),
    )
    .small()
    .child(label.into())
}

pub fn status_pill(label: impl Into<SharedString>, active: bool) -> Div {
    let (bg, border, dot, text_col): (
        gpui_kit::Hsla,
        gpui_kit::Hsla,
        gpui_kit::Hsla,
        gpui_kit::Hsla,
    ) = if active {
        (
            theme::accent().opacity(0.12),
            theme::accent().opacity(0.35),
            theme::accent(),
            theme::accent(),
        )
    } else {
        (
            theme::raised(),
            theme::border_subtle(),
            theme::text_muted(),
            theme::text_secondary(),
        )
    };

    h_flex()
        .px(px(12.))
        .py(px(3.))
        .gap(px(6.))
        .items_center()
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(div().size(px(6.)).rounded_full().bg(dot))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(text_col)
                .child(label.into()),
        )
}

/// Buttons share the field height (`h_8`, the input/select Medium
/// height) so every control in a row aligns. Size tiers at call sites
/// still set padding, icon, and text size; the Button replays caller
/// style last, so this height wins over xsmall/small heights.
pub fn btn(id: impl Into<ElementId>) -> Button {
    Button::new(id).cursor_pointer().text_xs().h_8()
}

pub fn btn_disableable(id: impl Into<ElementId>, disabled: bool) -> Button {
    if disabled {
        Button::new(id).text_xs().h_8().disabled(true)
    } else {
        btn(id)
    }
}

fn focused_field_frame(focused: bool) -> Div {
    div()
        .w_full()
        .min_w_0()
        .rounded(px(6.))
        .bg(theme::bg_input())
        .border_1()
        .border_color(if focused {
            theme::text_secondary()
        } else {
            theme::border_input()
        })
        .when(focused, |el| {
            el.shadow(vec![BoxShadow {
                color: theme::primary().opacity(0.18),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.5),
                inset: false,
            }])
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
}

pub fn clean_input(state: &Entity<InputState>, window: &Window, cx: &App) -> Div {
    clean_input_disableable(state, window, cx, false)
}

pub fn clean_input_disableable(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    disabled: bool,
) -> Div {
    let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
    focused_field_frame(focused).child(Input::new(state).appearance(false).disabled(disabled))
}

/// Multi-line field in the same frame as inputs. The frame matters
/// beyond styling: its mouse-down stop-propagation shields the editor
/// from the app root, which refocuses its own handle on any left click
/// that bubbles up and would otherwise steal the textarea's focus.
pub fn clean_textarea_disableable(
    state: &Entity<TextareaState>,
    height: impl Into<DefiniteLength>,
    window: &Window,
    cx: &App,
    disabled: bool,
) -> Div {
    let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
    focused_field_frame(focused).child(
        Textarea::new(state)
            .appearance(false)
            .disabled(disabled)
            .small()
            .h(height.into())
            .font_family("Consolas")
            .text_xs(),
    )
}

pub fn clean_select(
    state: &Entity<SelectState<SearchableVec<SharedString>>>,
    _small: bool,
    window: &Window,
    cx: &App,
) -> Div {
    clean_select_disableable(state, _small, window, cx, false)
}

pub fn clean_select_disableable(
    state: &Entity<SelectState<SearchableVec<SharedString>>>,
    _small: bool,
    window: &Window,
    cx: &App,
    disabled: bool,
) -> Div {
    let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
    // Selects always render at the field height (Medium, same as
    // inputs). The `small` tier is kept in the signature for existing
    // call sites but no longer lowers the trigger.
    let sel = Select::new(state)
        .appearance(false)
        .disabled(disabled)
        .w_full();
    focused_field_frame(focused).child(sel)
}

pub fn clean_switch_disableable(
    id: impl Into<ElementId>,
    checked: bool,
    on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
    disabled: bool,
) -> BaseSwitch {
    let id = id.into();
    let bg_width = px(36.);
    let bg_height = px(20.);
    let thumb_size = px(16.);
    let inset = px(2.);
    let thumb_x = spring(
        (id.clone(), "thumb"),
        if checked {
            bg_width - thumb_size - inset * 2.
        } else {
            px(0.)
        },
        cx.theme().motion_tokens().spring_move,
        window,
        cx,
    );
    let checked_bg: gpui_kit::Background = theme::primary().into();
    let unchecked_bg: gpui_kit::Background = cx.theme().tokens.switch.into();
    let thumb_bg = if checked {
        rgb(0x101010)
    } else {
        rgb(0x8A8A8A)
    };

    BaseSwitch::new(id.clone())
        .checked(checked)
        .disabled(disabled)
        .when(!disabled, |switch| switch.cursor_pointer())
        .on_change(move |next, _, window, cx| on_toggle(&next, window, cx))
        .child(
            SwitchTrack::new((id, "track"))
                .checked(checked)
                .disabled(disabled)
                .w(bg_width)
                .h(bg_height)
                .flex_shrink_0()
                .rounded(bg_height)
                .flex()
                .items_center()
                .border_1()
                .border_color(cx.theme().transparent)
                .p(inset - px(1.))
                .bg(if checked { checked_bg } else { unchecked_bg })
                .child(
                    SwitchThumb::new(checked)
                        .disabled(disabled)
                        .rounded(bg_height)
                        .size(thumb_size)
                        .left(thumb_x)
                        .bg(thumb_bg),
                ),
        )
}

pub fn table_container(_cx: &App) -> Div {
    // No border or background of its own: tables sit directly on the card
    // surface, so wrapping them here would draw a second frame.
    v_flex()
        .w_full()
        .min_w_0()
        .rounded(px(8.))
        .overflow_hidden()
}

pub fn table_header_row(cx: &App) -> Div {
    let app_theme = cx.theme();
    h_flex()
        .w_full()
        .min_w_0()
        .px(px(12.))
        .py(px(8.))
        .gap(px(10.))
        .bg(theme::bg_card())
        .border_b_1()
        .border_color(theme::border_subtle())
        .text_xs()
        .font_semibold()
        .text_color(app_theme.muted_foreground)
}

pub fn table_row(is_last: bool, cx: &App) -> Div {
    let app_theme = cx.theme();
    let row = h_flex()
        .w_full()
        .min_w_0()
        .px(px(12.))
        .py(px(10.))
        .gap(px(10.))
        .items_center()
        .text_xs()
        .text_color(app_theme.foreground);
    if is_last {
        row
    } else {
        row.border_b_1().border_color(theme::border_subtle())
    }
}

pub fn download_progress_toast(
    prog: &crate::backend::models_mgr::DownloadProgress,
    on_cancel: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let downloaded_str = crate::backend::models_mgr::format_bytes(prog.downloaded);
    let total_str = if prog.total > 0 {
        format!(
            "{downloaded_str} / {}",
            crate::backend::models_mgr::format_bytes(prog.total)
        )
    } else {
        downloaded_str
    };
    let speed_str = if prog.speed_bps > 0.0 {
        format!(
            "{}/s",
            crate::backend::models_mgr::format_bytes(prog.speed_bps as u64)
        )
    } else if prog.status.starts_with("Extracting") || prog.status.starts_with("Downloading CUDA") {
        prog.status.clone()
    } else {
        "Starting...".into()
    };

    v_flex()
        .w_full()
        .p(px(14.))
        .gap(px(8.))
        .rounded(px(10.))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .shadow(vec![BoxShadow {
            color: gpui_kit::Hsla::black().opacity(0.45),
            offset: point(px(0.), px(6.)),
            blur_radius: px(16.),
            spread_radius: px(0.),
            inset: false,
        }])
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.foreground)
                        .child("Downloading..."),
                )
                .child(
                    h_flex()
                        .gap(px(6.))
                        .items_center()
                        .child(
                            div()
                                .px(px(6.))
                                .py(px(1.))
                                .rounded(px(5.))
                                .bg(theme::bg_sidebar())
                                .border_1()
                                .border_color(theme::border_subtle())
                                .text_xs()
                                .font_family("Consolas")
                                .text_color(theme.muted_foreground)
                                .child(format!("{:.0}%", prog.percentage)),
                        )
                        .child(
                            btn("cancel-download-toast")
                                .xsmall()
                                .ghost()
                                .icon(LucideIcon::X)
                                .on_click(on_cancel),
                        ),
                ),
        )
        .child(
            div()
                .w_full()
                .text_xs()
                .text_color(theme.muted_foreground)
                .truncate()
                .child(prog.filename.clone()),
        )
        .child(Progress::new("active-dl-progress").value(prog.percentage))
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .font_family("Consolas")
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(speed_str)
                .child(total_str),
        )
}

pub fn status_toast(
    toast: &crate::models::ToastItem,
    on_close: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let (icon, color): (LucideIcon, gpui_kit::Hsla) = match toast.kind {
        crate::models::ToastKind::Success => (LucideIcon::CircleCheck, rgb(0x22C55E).into()),
        crate::models::ToastKind::Info => (LucideIcon::Info, rgb(0x60A5FA).into()),
        crate::models::ToastKind::Warning => (LucideIcon::TriangleAlert, rgb(0xF59E0B).into()),
        crate::models::ToastKind::Error => (LucideIcon::CircleAlert, rgb(0xEF4444).into()),
    };

    h_flex()
        .w_full()
        .p(px(12.))
        .gap(px(10.))
        .items_start()
        .rounded(px(10.))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .shadow(vec![BoxShadow {
            color: gpui_kit::Hsla::black().opacity(0.45),
            offset: point(px(0.), px(6.)),
            blur_radius: px(16.),
            spread_radius: px(0.),
            inset: false,
        }])
        .child(
            div()
                .pt(px(1.))
                .child(Icon::new(icon).small().text_color(color)),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(color)
                        .child(toast.title.clone()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(toast.message.clone()),
                ),
        )
        .child(
            btn(("close-toast", toast.id as usize))
                .xsmall()
                .ghost()
                .icon(LucideIcon::X)
                .on_click(on_close),
        )
}

pub fn troubleshoot_report_card(
    lines: &[SharedString],
    on_close: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    surface_card(cx)
        .p(px(14.))
        .gap(px(8.))
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .child("System Diagnostics Report"),
                )
                .child(
                    btn("close-diag-btn")
                        .xsmall()
                        .label("Dismiss")
                        .on_click(on_close),
                ),
        )
        .child(
            v_flex()
                .w_full()
                .p(px(10.))
                .gap(px(4.))
                .rounded(px(6.))
                .bg(theme::bg_input())
                .border_1()
                .border_color(theme::border_subtle())
                .font_family("Consolas")
                .text_xs()
                .text_color(theme.foreground)
                .children(lines.iter().cloned().map(|l| div().child(l))),
        )
}
