use seedx::prelude::*;

/// Editor-specific tokens built on top of Seedx's active `Theme`.
pub struct EditorPalette {
    pub gutter_bg: Color,
    pub gutter_text: Color,
    pub active_line: Color,
    pub tab_active: Color,
    pub tab_inactive: Color,
    pub cursor: Color,
}

impl EditorPalette {
    pub fn from_theme(theme: &Theme) -> Self {
        let is_dark = theme.mode == ThemeMode::Dark;
        if is_dark {
            Self {
                gutter_bg: Color::hex(0x11141a),
                gutter_text: Color::hex(0x6b7280),
                active_line: Color::hex(0x1c212b),
                tab_active: Color::hex(0x1e2430),
                tab_inactive: Color::hex(0x14171d),
                cursor: Color::hex(0x60a5fa),
            }
        } else {
            Self {
                gutter_bg: Color::hex(0xf1f5f9),
                gutter_text: Color::hex(0x94a3b8),
                active_line: Color::hex(0xe2e8f0),
                tab_active: Color::hex(0xffffff),
                tab_inactive: Color::hex(0xe2e8f0),
                cursor: Color::hex(0x2563eb),
            }
        }
    }
}
