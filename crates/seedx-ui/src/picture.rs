use gpui::{
    AbsoluteLength, App, Image, ImageFormat, IntoElement, RenderOnce, Styled, Window, img, px,
};
use seedx_theme::IntoPx;
use std::sync::Arc;

/// PNG image / app icon element rendered natively via GPUI `img()`.
#[derive(IntoElement)]
pub struct AppIcon {
    png_bytes: &'static [u8],
    size: gpui::Pixels,
    radius: Option<gpui::Pixels>,
}

/// Renders an embedded PNG image (such as your app icon) using GPUI's `img()`.
pub fn app_icon(png_bytes: &'static [u8]) -> AppIcon {
    AppIcon {
        png_bytes,
        size: px(24.0),
        radius: None,
    }
}

impl AppIcon {
    /// Sets both width and height in pixels (default: `24`).
    pub fn size(mut self, size: impl IntoPx) -> Self {
        self.size = size.into_px();
        self
    }

    /// Sets corner radius in pixels.
    pub fn rounded(mut self, radius: impl IntoPx) -> Self {
        self.radius = Some(radius.into_px());
        self
    }
}

impl RenderOnce for AppIcon {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let image = Arc::new(Image::from_bytes(ImageFormat::Png, self.png_bytes.to_vec()));
        let mut el = img(image).size(self.size);
        if let Some(radius) = self.radius {
            let r: AbsoluteLength = radius.into();
            let c = &mut el.style().corner_radii;
            c.top_left = Some(r);
            c.top_right = Some(r);
            c.bottom_right = Some(r);
            c.bottom_left = Some(r);
        }
        el
    }
}
