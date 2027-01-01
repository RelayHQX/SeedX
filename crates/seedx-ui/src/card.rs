use crate::layout::column;
use crate::text::text;
use gpui::prelude::FluentBuilder;
use gpui::{AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Window};
use seedx_theme::Theme;

/// Surface card container supporting `.title(...)`, `.subtitle(...)`, and `.child(...)`.
#[derive(IntoElement)]
pub struct Card {
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    children: Vec<AnyElement>,
}

/// Creates a [`Card`] surface container.
pub fn card() -> Card {
    Card {
        title: None,
        subtitle: None,
        children: Vec::new(),
    }
}

impl Card {
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).colors;
        let has_header = self.title.is_some() || self.subtitle.is_some();

        column()
            .fill()
            .padding(20)
            .gap(12)
            .rounded(10)
            .background(c.surface)
            .border(1, c.border)
            .when(has_header, |card| {
                card.child(
                    column()
                        .gap(4)
                        .when_some(self.title, |el, t| el.child(text(t).size(18).semibold()))
                        .when_some(self.subtitle, |el, s| el.child(text(s).muted())),
                )
            })
            .children(self.children)
    }
}
