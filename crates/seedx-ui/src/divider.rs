use gpui::{App, IntoElement, RenderOnce, Styled, Window, div, px};
use seedx_theme::Theme;

/// Thin separator line (horizontal by default).
#[derive(IntoElement)]
pub struct Divider {
    vertical: bool,
}

/// Creates a 1px horizontal [`Divider`].
pub fn divider() -> Divider {
    Divider { vertical: false }
}

impl Divider {
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let border = Theme::current(cx).colors.border.to_gpui();
        if self.vertical {
            div().h_full().w(px(1.0)).bg(border)
        } else {
            div().w_full().h(px(1.0)).bg(border)
        }
    }
}
