use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Hsla, rgb};

pub fn bg_app() -> Hsla {
    rgb(0x181818).into()
}

pub fn bg_sidebar() -> Hsla {
    rgb(0x272727).into()
}

pub fn bg_card() -> Hsla {
    rgb(0x272727).into()
}

pub fn bg_input() -> Hsla {
    rgb(0x1F1F1F).into()
}

pub fn sky_accent() -> Hsla {
    rgb(0xFAFAFA).into()
}

pub fn border_subtle() -> Hsla {
    rgb(0x3A3A3A).into()
}

pub fn border_input() -> Hsla {
    rgb(0x3F3F3F).into()
}

pub fn apply_llama_dark_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        let accent = sky_accent();
        let app_bg = bg_app();
        let sidebar_bg = bg_sidebar();
        let card_bg = bg_card();
        let border = border_subtle();
        let input_border = border_input();
        let text_high: Hsla = rgb(0xFCFCFC).into();
        let text_muted: Hsla = rgb(0xA3A3A3).into();
        let dark_fg: Hsla = rgb(0x101010).into();

        theme.colors.background = app_bg;
        theme.colors.foreground = text_high;
        theme.colors.muted = card_bg;
        theme.colors.muted_foreground = text_muted;
        theme.colors.secondary = card_bg;
        theme.colors.secondary_foreground = text_high;
        theme.colors.popover = card_bg;
        theme.colors.popover_foreground = text_high;
        theme.colors.border = border;
        theme.colors.input = input_border;
        theme.colors.primary = accent;
        theme.colors.primary_foreground = dark_fg;
        theme.colors.primary_hover = rgb(0xE4E4E7).into();
        theme.colors.primary_active = rgb(0xD4D4D8).into();
        theme.colors.accent = rgb(0x303030).into();
        theme.colors.accent_foreground = text_high;
        theme.tokens.accent = Hsla::from(rgb(0x333333)).into();
        theme.colors.list = card_bg;
        theme.colors.list_even = card_bg;
        theme.colors.list_hover = rgb(0x303030).into();
        theme.colors.list_active = rgb(0x363636).into();
        theme.colors.list_active_border = accent;
        theme.colors.ring = Hsla::transparent_black();
        theme.colors.sidebar = sidebar_bg;
        theme.colors.sidebar_border = border;
        theme.colors.sidebar_accent = rgb(0x333333).into();
        theme.colors.sidebar_accent_foreground = text_high;
        theme.colors.sidebar_primary = accent;
        theme.colors.sidebar_primary_foreground = dark_fg;
        theme.colors.slider_bar = accent;
        theme.colors.slider_thumb = dark_fg;
        theme.tokens.slider_thumb = dark_fg.into();
        theme.colors.switch = input_border;
        theme.colors.switch_thumb = dark_fg;
        theme.tokens.switch_thumb = dark_fg.into();
        theme.colors.table_head = bg_input();
        theme.colors.table_head_foreground = text_muted;
    });
}
