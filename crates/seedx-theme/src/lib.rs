use gpui::{App, Fill, Global, Hsla, Pixels, Rgba, px, rgb, rgba};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Ergonomic pixel conversion trait so Seedx helpers accept `12`, `12.0`, or `px(12.0)`.
pub trait IntoPx {
    fn into_px(self) -> Pixels;
}

impl IntoPx for Pixels {
    fn into_px(self) -> Pixels {
        self
    }
}

impl IntoPx for f32 {
    fn into_px(self) -> Pixels {
        px(self)
    }
}

impl IntoPx for i32 {
    fn into_px(self) -> Pixels {
        px(self as f32)
    }
}

impl IntoPx for u32 {
    fn into_px(self) -> Pixels {
        px(self as f32)
    }
}

/// Seedx color wrapper around GPUI's `Rgba` with common constants and conversions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub Rgba);

impl Color {
    pub const BLACK: Self = Self(Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    });

    pub const WHITE: Self = Self(Rgba {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    });

    pub const TRANSPARENT: Self = Self(Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    });

    /// Creates an opaque color from a `0xRRGGBB` hex literal.
    pub fn hex(hex: u32) -> Self {
        Self(rgb(hex))
    }

    /// Creates a color from a `0xRRGGBBAA` hex literal.
    pub fn hexa(hex: u32) -> Self {
        Self(rgba(hex))
    }

    /// Converts directly to GPUI `Rgba`.
    pub fn to_gpui(self) -> Rgba {
        self.0
    }
}

impl From<Color> for Rgba {
    fn from(value: Color) -> Self {
        value.0
    }
}

impl From<Rgba> for Color {
    fn from(value: Rgba) -> Self {
        Self(value)
    }
}

impl From<Color> for Hsla {
    fn from(value: Color) -> Self {
        value.0.into()
    }
}

impl From<Color> for Fill {
    fn from(value: Color) -> Self {
        value.0.into()
    }
}

/// Theme preset mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

/// Design tokens for Seedx's built-in components and user views.
#[derive(Clone, Copy, Debug)]
pub struct ThemeColors {
    pub bg: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub primary: Color,
    pub primary_hover: Color,
    pub danger: Color,
    pub danger_hover: Color,
    pub success: Color,
    pub accent_soft: Color,
}

/// Application theme installed as a GPUI `Global`.
#[derive(Clone, Debug)]
pub struct Theme {
    pub mode: ThemeMode,
    pub font: String,
    pub colors: ThemeColors,
}

impl Global for Theme {}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            font: "Inter".to_string(),
            colors: ThemeColors {
                bg: Color::hex(0x0f1115),
                sidebar: Color::hex(0x14171d),
                surface: Color::hex(0x1a1e26),
                surface_hover: Color::hex(0x232833),
                border: Color::hex(0x2a303c),
                text: Color::hex(0xf3f4f6),
                text_muted: Color::hex(0x9ca3af),
                primary: Color::hex(0x2563eb),
                primary_hover: Color::hex(0x1d4ed8),
                danger: Color::hex(0xdc2626),
                danger_hover: Color::hex(0xb91c1c),
                success: Color::hex(0x16a34a),
                accent_soft: Color::hex(0x1e293b),
            },
        }
    }

    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            font: "Inter".to_string(),
            colors: ThemeColors {
                bg: Color::hex(0xf8fafc),
                sidebar: Color::hex(0xf1f5f9),
                surface: Color::hex(0xffffff),
                surface_hover: Color::hex(0xe2e8f0),
                border: Color::hex(0xcbd5e1),
                text: Color::hex(0x0f172a),
                text_muted: Color::hex(0x64748b),
                primary: Color::hex(0x2563eb),
                primary_hover: Color::hex(0x1d4ed8),
                danger: Color::hex(0xdc2626),
                danger_hover: Color::hex(0xb91c1c),
                success: Color::hex(0x16a34a),
                accent_soft: Color::hex(0xe2e8f0),
            },
        }
    }

    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "light" => Self::light(),
            _ => Self::dark(),
        }
    }

    pub fn with_font(mut self, font: impl Into<String>) -> Self {
        self.font = font.into();
        self
    }

    /// Reads the active theme from GPUI globals, falling back to `Theme::dark()`.
    pub fn current(cx: &App) -> Theme {
        cx.try_global::<Theme>().cloned().unwrap_or_default()
    }
}
