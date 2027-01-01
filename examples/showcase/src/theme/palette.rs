use seedx::prelude::*;
use seedx_colors::Palette;

/// App-specific semantic colors layered over Seedx's `Theme` and the `seedx-colors` plugin.
pub struct ShowcasePalette {
    pub code_accent: Color,
    pub chart_bg: Color,
    pub success_soft: Color,
}

impl ShowcasePalette {
    pub fn from_app(theme: &Theme, palette: Palette) -> Self {
        match theme.mode {
            ThemeMode::Dark => Self {
                code_accent: palette.neutral.s200,
                chart_bg: Color::BLACK,
                success_soft: palette.emerald.s400,
            },
            ThemeMode::Light => Self {
                code_accent: palette.blue.s600,
                chart_bg: palette.slate.s100,
                success_soft: palette.emerald.s600,
            },
        }
    }
}
