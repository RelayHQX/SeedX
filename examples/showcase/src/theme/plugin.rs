use seedx::prelude::*;
use seedx_colors::{ColorsPlugin, Palette, hex, rgba};

/// Builds the pure-black (`#000000`) + `white/10` theme powered by `seedx-colors`.
pub fn black_white10_theme(palette: Palette, accent: Option<Color>) -> Theme {
    let white_5 = rgba(255, 255, 255, 13);
    let white_10 = rgba(255, 255, 255, 26);
    let white_18 = rgba(255, 255, 255, 46);
    let white_22 = rgba(255, 255, 255, 56);

    let (primary, primary_hover) = match accent {
        Some(col) => (col, white_22),
        None => (white_10, white_18),
    };

    Theme {
        mode: ThemeMode::Dark,
        font: "Inter".to_string(),
        colors: ThemeColors {
            bg: hex(0x000000),
            sidebar: hex(0x000000),
            surface: white_5,
            surface_hover: white_10,
            border: white_10,
            text: hex(0xffffff),
            text_muted: palette.neutral.s400,
            primary,
            primary_hover,
            danger: white_10,
            danger_hover: palette.rose.s600,
            success: palette.emerald.s400,
            accent_soft: white_10,
        },
    }
}

/// Custom Seedx plugin that depends on `ColorsPlugin` and installs the pure-black + `white/10` theme.
#[derive(Default)]
pub struct ShowcaseThemePlugin;

impl Plugin for ShowcaseThemePlugin {
    fn name(&self) -> &'static str {
        "showcase-black-theme"
    }

    fn build(&mut self, app: &mut PluginContext<'_>) {
        // Demonstrates plugin dependency: `ColorsPlugin` is guaranteed to set up first.
        app.plugin(ColorsPlugin::new());
    }

    fn setup(&mut self, cx: &mut gpui::App) {
        let palette = Palette::current(cx);
        cx.set_global(black_white10_theme(palette, None));
    }
}
