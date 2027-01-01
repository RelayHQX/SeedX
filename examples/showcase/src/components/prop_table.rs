use crate::components::section_panel;
use crate::state::PropSpec;
use crate::theme::ShowcasePalette;
use seedx::prelude::*;
use seedx_colors::Palette;

pub struct PropTable {
    pub props: &'static [PropSpec],
}

impl RenderOnce for PropTable {
    fn render(self, window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = theme.colors;
        let sp = ShowcasePalette::from_app(&theme, Palette::current(cx));
        let stacked = window.viewport_size().width < px(1060.0);

        section_panel(
            "Properties & API Reference",
            "Every builder method and trait available on this group",
        )
        .child(
            column()
                .fill_width()
                .raw(|d| d.min_w_0().flex_shrink_0())
                .rounded(8)
                .border(1, c.border)
                .background(c.bg)
                .children(self.props.iter().enumerate().map(|(idx, prop)| {
                    if stacked {
                        column()
                            .fill_width()
                            .raw(|d| d.min_w_0().flex_shrink_0())
                            .padding_x(12)
                            .padding_y(10)
                            .gap(4)
                            .when(idx > 0, |r| {
                                r.raw(move |d| d.border_t_1().border_color(c.border.to_gpui()))
                            })
                            .child(
                                row()
                                    .fill_width()
                                    .wrap()
                                    .justify_between()
                                    .gap(8)
                                    .child(text(prop.name).semibold().color(sp.code_accent))
                                    .child(text(prop.signature).size(12).muted()),
                            )
                            .child(text(prop.description).size(13))
                            .into_any_element()
                    } else {
                        row()
                            .fill_width()
                            .raw(|d| d.min_w_0().flex_shrink_0())
                            .padding_x(12)
                            .padding_y(10)
                            .gap(12)
                            .align_center()
                            .when(idx > 0, |r| {
                                r.raw(move |d| d.border_t_1().border_color(c.border.to_gpui()))
                            })
                            .child(
                                container()
                                    .width(265)
                                    .raw(|d| d.flex_shrink_0())
                                    .child(text(prop.name).semibold().color(sp.code_accent)),
                            )
                            .child(
                                container()
                                    .width(210)
                                    .raw(|d| d.flex_shrink_0())
                                    .child(text(prop.signature).size(12).muted()),
                            )
                            .child(
                                container()
                                    .raw(|d| d.flex_1().min_w_0())
                                    .child(text(prop.description).size(13)),
                            )
                            .into_any_element()
                    }
                })),
        )
    }
}

seedx::into_element!(PropTable);
