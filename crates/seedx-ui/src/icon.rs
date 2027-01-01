use gpui::{App, IntoElement, RenderOnce, SharedString, Styled, Window, px, svg};
use seedx_theme::{Color, IntoPx, Theme};

enum IconSource {
    Bytes(&'static [u8]),
    Path(SharedString),
}

/// Vector SVG icon component with theme-aware default color and sizing.
#[derive(IntoElement)]
pub struct Icon {
    source: IconSource,
    size: gpui::Pixels,
    color: Option<Color>,
    muted: bool,
}

/// Creates an [`Icon`] from embedded SVG bytes (e.g. `include_bytes!("...")`).
pub fn icon(svg_bytes: &'static [u8]) -> Icon {
    Icon {
        source: IconSource::Bytes(svg_bytes),
        size: px(16.0),
        color: None,
        muted: false,
    }
}

/// Creates an [`Icon`] loaded by asset path from GPUI's configured `AssetSource`.
pub fn icon_path(path: impl Into<SharedString>) -> Icon {
    Icon {
        source: IconSource::Path(path.into()),
        size: px(16.0),
        color: None,
        muted: false,
    }
}

impl Icon {
    /// Sets both width and height in pixels (default: `16`).
    pub fn size(mut self, size: impl IntoPx) -> Self {
        self.size = size.into_px();
        self
    }

    /// Sets the icon tint color.
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Uses `theme.colors.text_muted` as the tint color.
    pub fn muted(mut self) -> Self {
        self.muted = true;
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let color = self.color.unwrap_or(if self.muted {
            theme.colors.text_muted
        } else {
            theme.colors.text
        });

        let el = match self.source {
            IconSource::Bytes(bytes) => svg().data(bytes),
            IconSource::Path(path) => svg().path(path),
        };

        el.size(self.size).text_color(color.to_gpui())
    }
}
