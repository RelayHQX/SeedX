use seedx::prelude::*;

/// Showcase surface panel built with `column()` + `container()` styling tokens.
pub struct SectionPanel {
    title: SharedString,
    subtitle: SharedString,
    children: Vec<AnyElement>,
}

pub fn section_panel(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
) -> SectionPanel {
    SectionPanel {
        title: title.into(),
        subtitle: subtitle.into(),
        children: Vec::new(),
    }
}

impl ParentElement for SectionPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SectionPanel {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;

        column()
            .fill_width()
            .raw(|d| d.min_w_0().flex_shrink_0())
            .padding(20)
            .gap(12)
            .rounded(10)
            .background(c.surface)
            .border(1, c.border)
            .child(
                column()
                    .fill_width()
                    .raw(|d| d.min_w_0())
                    .gap(4)
                    .child(text(self.title).size(18).semibold())
                    .child(text(self.subtitle).muted()),
            )
            .children(self.children)
    }
}

seedx::into_element!(SectionPanel);
