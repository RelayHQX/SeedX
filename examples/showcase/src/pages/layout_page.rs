use crate::components::section_panel;
use seedx::prelude::*;
use seedx_colors::ColorsExt;

#[derive(Default)]
pub struct LayoutPage;

impl View for LayoutPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let c = cx.theme().colors;
        let p = cx.palette();

        section_panel(
            "Interactive Layout & SeedxStyled Preview",
            "column(), row().wrap(), container(), spacer(), space(), plus SeedxStyled on raw GPUI div()",
        )
        .child(
            row()
                .fill_width()
                .wrap()
                .gap(12)
                .align_center()
                .padding(14)
                .rounded(10)
                .background(c.bg)
                .border(1, c.border)
                .child(
                    container()
                        .padding(12)
                        .rounded(8)
                        .background(p.blue.s600)
                        .child(text("Left box").color(Color::WHITE).semibold()),
                )
                .child(space(8))
                .child(
                    container()
                        .padding_x(14)
                        .padding_y(8)
                        .rounded(8)
                        .background(c.surface)
                        .border(1, c.border)
                        .child(text("space(8) + padding_x/y")),
                )
                .child(spacer())
                .child(
                    div()
                        .padding(10)
                        .radius(999)
                        .background(p.emerald.s600)
                        .child(text("spacer() pushed right").color(Color::WHITE).size(12)),
                ),
        )
    }
}
