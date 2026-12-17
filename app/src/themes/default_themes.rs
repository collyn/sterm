use pathfinder_color::ColorU;
use warp_core::ui::{
    color::OPAQUE,
    theme::{
        AnsiColor, AnsiColors, Details, Fill, SurfaceColors, TerminalColors, WarpTheme,
    },
};

const DARK_MODE_NORMAL_COLORS: AnsiColors = AnsiColors::new(
    AnsiColor::from_u32(0x616161FF),
    AnsiColor::from_u32(0xFF8272FF),
    AnsiColor::from_u32(0xB4FA72FF),
    AnsiColor::from_u32(0xFEFDC2FF),
    AnsiColor::from_u32(0xA5D5FEFF),
    AnsiColor::from_u32(0xFF8FFDFF),
    AnsiColor::from_u32(0xD0D1FEFF),
    AnsiColor::from_u32(0xF1F1F1FF),
);
const DARK_MODE_BRIGHT_COLORS: AnsiColors = AnsiColors::new(
    AnsiColor::from_u32(0x8E8E8EFF),
    AnsiColor::from_u32(0xFFC4BDFF),
    AnsiColor::from_u32(0xD6FCB9FF),
    AnsiColor::from_u32(0xFEFDD5FF),
    AnsiColor::from_u32(0xC1E3FEFF),
    AnsiColor::from_u32(0xFFB1FEFF),
    AnsiColor::from_u32(0xE5E6FEFF),
    AnsiColor::from_u32(0xFEFFFFFF),
);

const LIGHT_MODE_NORMAL_COLORS: AnsiColors = AnsiColors::new(
    AnsiColor::from_u32(0x212121FF),
    AnsiColor::from_u32(0xC30771FF),
    AnsiColor::from_u32(0x10A778FF),
    AnsiColor::from_u32(0xA89C14FF),
    AnsiColor::from_u32(0x008EC4FF),
    AnsiColor::from_u32(0x523C79FF),
    AnsiColor::from_u32(0x20A5BAFF),
    AnsiColor::from_u32(0xE0E0E0FF),
);
const LIGHT_MODE_BRIGHT_COLORS: AnsiColors = AnsiColors::new(
    AnsiColor::from_u32(0x212121FF),
    AnsiColor::from_u32(0xFB007AFF),
    AnsiColor::from_u32(0x5FD7AFFF),
    AnsiColor::from_u32(0xF3E430FF),
    AnsiColor::from_u32(0x20BBFCFF),
    AnsiColor::from_u32(0x6855DEFF),
    AnsiColor::from_u32(0x4FB8CCFF),
    AnsiColor::from_u32(0xF1F1F1FF),
);

pub(super) fn light_mode_colors() -> TerminalColors {
    TerminalColors::new(LIGHT_MODE_NORMAL_COLORS, LIGHT_MODE_BRIGHT_COLORS)
}

pub(super) fn dark_mode_colors() -> TerminalColors {
    TerminalColors::new(DARK_MODE_NORMAL_COLORS, DARK_MODE_BRIGHT_COLORS)
}

const DARK_MODERN_NORMAL_COLORS: AnsiColors = AnsiColors::new(
    AnsiColor::from_u32(0x000000FF),
    AnsiColor::from_u32(0xCD3131FF),
    AnsiColor::from_u32(0x0DBC79FF),
    AnsiColor::from_u32(0xE5E510FF),
    AnsiColor::from_u32(0x2472C8FF),
    AnsiColor::from_u32(0xBC3FBCFF),
    AnsiColor::from_u32(0x11A8CDFF),
    AnsiColor::from_u32(0xE5E5E5FF),
);
const DARK_MODERN_BRIGHT_COLORS: AnsiColors = AnsiColors::new(
    AnsiColor::from_u32(0x666666FF),
    AnsiColor::from_u32(0xF14C4CFF),
    AnsiColor::from_u32(0x23D18BFF),
    AnsiColor::from_u32(0xF5F543FF),
    AnsiColor::from_u32(0x3B8EEAFF),
    AnsiColor::from_u32(0xD670D6FF),
    AnsiColor::from_u32(0x29B8DBFF),
    AnsiColor::from_u32(0xE5E5E5FF),
);
const LIGHT_MODERN_NORMAL_COLORS: AnsiColors = AnsiColors::new(
    AnsiColor::from_u32(0x000000FF),
    AnsiColor::from_u32(0xCD3131FF),
    AnsiColor::from_u32(0x107C10FF),
    AnsiColor::from_u32(0x949800FF),
    AnsiColor::from_u32(0x0451A5FF),
    AnsiColor::from_u32(0xBC05BCFF),
    AnsiColor::from_u32(0x0598BCFF),
    AnsiColor::from_u32(0x555555FF),
);
const LIGHT_MODERN_BRIGHT_COLORS: AnsiColors = AnsiColors::new(
    AnsiColor::from_u32(0x666666FF),
    AnsiColor::from_u32(0xF14C4CFF),
    AnsiColor::from_u32(0x14CE14FF),
    AnsiColor::from_u32(0xB5BA00FF),
    AnsiColor::from_u32(0x3B8EEAFF),
    AnsiColor::from_u32(0xD670D6FF),
    AnsiColor::from_u32(0x29B8DBFF),
    AnsiColor::from_u32(0xA5A5A5FF),
);

pub(super) fn dark_modern() -> WarpTheme {
    WarpTheme::new(
        Fill::Solid(ColorU::from_u32(0x1F1F1FFF)),
        ColorU::from_u32(0xCCCCCCFF),
        Fill::Solid(ColorU::from_u32(0x0078D4FF)),
        None,
        Some(Details::Darker),
        TerminalColors::new(DARK_MODERN_NORMAL_COLORS, DARK_MODERN_BRIGHT_COLORS),
        None,
        Some("Dark Modern".to_string()),
    )
    .with_surfaces(SurfaceColors {
        activity_bar: Some(ColorU::from_u32(0x181818FF)),
        side_bar: Some(ColorU::from_u32(0x181818FF)),
        tab_bar: Some(ColorU::from_u32(0x181818FF)),
        tab_active: Some(ColorU::from_u32(0x1F1F1FFF)),
        tab_inactive: Some(ColorU::from_u32(0x181818FF)),
        editor: Some(ColorU::from_u32(0x1F1F1FFF)),
        panel: Some(ColorU::from_u32(0x181818FF)),
        status_bar: Some(ColorU::from_u32(0x181818FF)),
        status_bar_foreground: Some(ColorU::from_u32(0xCCCCCCFF)),
        border: Some(ColorU::from_u32(0x2B2B2BFF)),
        focus_border: Some(ColorU::from_u32(0x0078D4FF)),
        badge: Some(ColorU::from_u32(0x616161FF)),
    })
}

pub(super) fn light_modern() -> WarpTheme {
    WarpTheme::new(
        Fill::Solid(ColorU::from_u32(0xFFFFFFFF)),
        ColorU::from_u32(0x3B3B3BFF),
        Fill::Solid(ColorU::from_u32(0x005FB8FF)),
        None,
        Some(Details::Lighter),
        TerminalColors::new(LIGHT_MODERN_NORMAL_COLORS, LIGHT_MODERN_BRIGHT_COLORS),
        None,
        Some("Light Modern".to_string()),
    )
    .with_surfaces(SurfaceColors {
        activity_bar: Some(ColorU::from_u32(0xF8F8F8FF)),
        side_bar: Some(ColorU::from_u32(0xF8F8F8FF)),
        tab_bar: Some(ColorU::from_u32(0xF8F8F8FF)),
        tab_active: Some(ColorU::from_u32(0xFFFFFFFF)),
        tab_inactive: Some(ColorU::from_u32(0xF8F8F8FF)),
        editor: Some(ColorU::from_u32(0xFFFFFFFF)),
        panel: Some(ColorU::from_u32(0xF8F8F8FF)),
        status_bar: Some(ColorU::from_u32(0xF8F8F8FF)),
        status_bar_foreground: Some(ColorU::from_u32(0x3B3B3BFF)),
        border: Some(ColorU::from_u32(0xE5E5E5FF)),
        focus_border: Some(ColorU::from_u32(0x005FB8FF)),
        badge: Some(ColorU::from_u32(0xCCCCCCFF)),
    })
}

/// Default bundled themes
pub fn dark_theme() -> WarpTheme {
    WarpTheme::new(
        Fill::Solid(ColorU::from_u32(0x000000FF)),
        ColorU::from_u32(0xffffffff),
        Fill::Solid(ColorU::from_u32(0x19AAD8FF)),
        None,
        Some(Details::Darker),
        dark_mode_colors(),
        None,
        Some("Dark".to_string()),
    )
}

pub fn light_theme() -> WarpTheme {
    WarpTheme::new(
        Fill::Solid(ColorU::white()),
        ColorU::new(17, 17, 17, OPAQUE),
        Fill::Solid(ColorU::from_u32(0x00c2ffff)),
        None,
        Some(Details::Lighter),
        light_mode_colors(),
        None,
        Some("Light".to_string()),
    )
}
