#![allow(dead_code)]

use std::time::Duration;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{Anchor, App, Hsla, Pixels, px, rgb};

pub const RADIUS_BAR: Pixels = px(2.);
pub const RADIUS_BAR_TRACK: Pixels = px(3.);
pub const RADIUS_FIELD: Pixels = px(6.);
pub const RADIUS_CARD: Pixels = px(8.);
pub const RADIUS_SURFACE: Pixels = px(10.);
pub const RADIUS_LARGE_SURFACE: Pixels = px(12.);

pub fn bg_app() -> Hsla {
    rgb(0x191919).into()
}

pub fn bg_sidebar() -> Hsla {
    rgb(0x1F1F1F).into()
}

pub fn bg_card() -> Hsla {
    rgb(0x272727).into()
}

pub fn bg_input() -> Hsla {
    rgb(0x1F1F1F).into()
}

pub fn bg_segment() -> Hsla {
    bg_card()
}

pub fn sky_accent() -> Hsla {
    rgb(0x17B88B).into()
}

pub fn accent() -> Hsla {
    sky_accent()
}

pub fn accent_green_soft() -> Hsla {
    accent().opacity(0.14)
}

pub fn accent_green_border() -> Hsla {
    accent().opacity(0.35)
}

pub fn primary() -> Hsla {
    rgb(0xFCFCFC).into()
}

pub fn on_primary() -> Hsla {
    rgb(0x191919).into()
}

pub fn primary_hover() -> Hsla {
    rgb(0xEDEDED).into()
}

pub fn primary_active() -> Hsla {
    rgb(0xDDDDDD).into()
}

pub fn text_primary() -> Hsla {
    rgb(0xFCFCFC).into()
}

pub fn text_secondary() -> Hsla {
    rgb(0xB8B8B8).into()
}

pub fn text_muted() -> Hsla {
    rgb(0x949494).into()
}

pub fn raised() -> Hsla {
    rgb(0x303030).into()
}

pub fn step() -> Hsla {
    rgb(0x404040).into()
}

pub fn pressed() -> Hsla {
    rgb(0x4F4F4F).into()
}

pub fn warning() -> Hsla {
    rgb(0xE0A84E).into()
}

pub fn warning_soft() -> Hsla {
    warning().opacity(0.14)
}

pub fn warning_border() -> Hsla {
    warning().opacity(0.35)
}

pub fn negative() -> Hsla {
    rgb(0xD43D42).into()
}

pub fn negative_hover() -> Hsla {
    rgb(0xBC3438).into()
}

pub fn negative_active() -> Hsla {
    rgb(0xA52C30).into()
}

pub fn negative_text() -> Hsla {
    rgb(0xFF6B6E).into()
}

pub fn negative_soft() -> Hsla {
    negative().opacity(0.16)
}

pub fn negative_border() -> Hsla {
    negative().opacity(0.40)
}

pub fn info() -> Hsla {
    rgb(0x60A5FA).into()
}

pub fn info_soft() -> Hsla {
    info().opacity(0.14)
}

pub fn info_border() -> Hsla {
    info().opacity(0.35)
}

pub fn border_subtle() -> Hsla {
    rgb(0x353535).into()
}

pub fn border_input() -> Hsla {
    rgb(0x4F4F4F).into()
}

pub fn focus_ring() -> Hsla {
    text_secondary()
}

pub fn focus_ring_glow() -> Hsla {
    rgb(0xFAFAFA).opacity(0.18).into()
}

pub fn apply_llama_dark_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        let fg = text_primary();
        let secondary_fg = text_secondary();
        let dark_fg = on_primary();

        theme.radius = RADIUS_FIELD;
        theme.radius_lg = RADIUS_CARD;
        theme.focus_ring = true;
        theme.shadow = false;
        theme.list.active_highlight = true;
        theme.motion.duration_normal = Duration::from_millis(250);
        theme.motion.duration_slow = Duration::from_millis(280);

        theme.colors.background = bg_app();
        theme.colors.foreground = fg;
        theme.colors.muted = bg_card();
        theme.colors.muted_foreground = text_muted();
        theme.colors.secondary = raised();
        theme.colors.secondary_foreground = secondary_fg;
        theme.colors.popover = raised();
        theme.colors.popover_foreground = fg;
        theme.colors.border = border_subtle();
        theme.colors.input = border_input();
        theme.colors.overlay = Hsla::black().opacity(0.68);
        theme.colors.primary = primary();
        theme.colors.primary_foreground = dark_fg;
        theme.colors.primary_hover = primary_hover();
        theme.colors.primary_active = primary_active();
        theme.colors.button = raised();
        theme.colors.button_hover = step();
        theme.colors.button_active = pressed();
        theme.colors.button_foreground = fg;
        theme.colors.button_primary = primary();
        theme.colors.button_primary_hover = primary_hover();
        theme.colors.button_primary_active = primary_active();
        theme.colors.button_primary_foreground = dark_fg;
        theme.colors.button_secondary = raised();
        theme.colors.button_secondary_hover = step();
        theme.colors.button_secondary_active = pressed();
        theme.colors.button_secondary_foreground = fg;
        theme.colors.button_danger = negative();
        theme.colors.button_danger_hover = negative_hover();
        theme.colors.button_danger_active = negative_active();
        theme.colors.button_danger_foreground = fg;
        theme.colors.danger = negative();
        theme.colors.danger_hover = negative_hover();
        theme.colors.danger_active = negative_active();
        theme.colors.danger_foreground = negative_text();
        theme.colors.success = accent();
        theme.colors.success_hover = accent();
        theme.colors.success_active = accent();
        theme.colors.success_foreground = accent();
        theme.colors.warning = warning();
        theme.colors.warning_hover = warning();
        theme.colors.warning_active = warning();
        theme.colors.warning_foreground = warning();
        theme.colors.info = info();
        theme.colors.info_hover = info();
        theme.colors.info_active = info();
        theme.colors.info_foreground = info();
        theme.colors.accent = step();
        theme.colors.accent_foreground = fg;
        theme.colors.chart_grid = border_subtle();
        theme.colors.list = raised();
        theme.colors.list_even = raised();
        theme.colors.list_hover = step();
        theme.colors.list_active = pressed();
        theme.colors.list_active_border = pressed();
        theme.colors.ring = focus_ring();
        theme.colors.selection = step();
        theme.colors.caret = fg;
        theme.colors.sidebar = bg_sidebar();
        theme.colors.sidebar_foreground = secondary_fg;
        theme.colors.sidebar_border = border_subtle();
        theme.colors.sidebar_accent = raised();
        theme.colors.sidebar_accent_foreground = fg;
        theme.colors.sidebar_primary = primary();
        theme.colors.sidebar_primary_foreground = dark_fg;
        theme.colors.slider_bar = primary();
        theme.colors.slider_thumb = dark_fg;
        theme.colors.switch = step();
        theme.colors.switch_thumb = dark_fg;
        theme.colors.table = bg_input();
        theme.colors.table_even = bg_input();
        theme.colors.table_head = bg_card();
        theme.colors.table_head_foreground = text_muted();
        theme.colors.table_active = step();
        theme.colors.table_active_border = border_subtle();
        theme.colors.table_hover = raised();
        theme.colors.table_row_border = Hsla::transparent_black();

        theme.notification.placement = Anchor::BottomRight;
        theme.notification.margins.right = px(20.);
        theme.notification.margins.bottom = px(20.);
        theme.notification.max_items = 4;
        theme.notification.width = px(360.);
    });
}
