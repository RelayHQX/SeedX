use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
};
use seedx_theme::Theme;

/// Small pill badge component.
#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
}

/// Creates a [`Badge`] pill.
pub fn badge(label: impl Into<SharedString>) -> Badge {
    Badge {
        label: label.into(),
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).colors;
        div()
            .px_2p5()
            .py_1()
            .rounded_full()
            .bg(c.accent_soft.to_gpui())
            .border_1()
            .border_color(c.border.to_gpui())
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(c.text.to_gpui())
            .child(self.label)
    }
}
