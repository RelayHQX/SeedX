use crate::services::docs_service;
use crate::state::{GITHUB_DOCS_URL, Section};
use crate::theme::assets::{BOOK_SVG, EXTERNAL_SVG};
use seedx::prelude::*;

pub struct SectionHeader {
    pub section: Section,
}

impl RenderOnce for SectionHeader {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;
        let docs_url = self.section.docs_url();

        row()
            .fill_width()
            .wrap()
            .justify_between()
            .align_center()
            .padding_y(4)
            .gap(12)
            .child(
                column()
                    .raw(|d| d.min_w_0())
                    .gap(4)
                    .child(
                        row()
                            .wrap()
                            .align_center()
                            .gap(10)
                            .child(text(self.section.label()).size(24).bold())
                            .child(badge("Seedx + GPUI")),
                    )
                    .child(text(self.section.subtitle()).muted()),
            )
            .child(
                row()
                    .wrap()
                    .gap(8)
                    .child(
                        button("Section Docs")
                            .id("section-docs-link")
                            .icon(EXTERNAL_SVG)
                            .secondary()
                            .background(c.accent_soft)
                            .bordered(1, c.border)
                            .on_raw_click(move |_, _, cx| {
                                docs_service::open_docs_url(docs_url, cx);
                            }),
                    )
                    .child(
                        button("All Docs")
                            .id("all-docs-link")
                            .icon(BOOK_SVG)
                            .secondary()
                            .background(c.accent_soft)
                            .bordered(1, c.border)
                            .on_raw_click(|_, _, cx| {
                                docs_service::open_docs_url(GITHUB_DOCS_URL, cx);
                            }),
                    ),
            )
            .raw(move |d| d.border_b_1().border_color(c.border.to_gpui()).pb_4())
    }
}

seedx::into_element!(SectionHeader);
