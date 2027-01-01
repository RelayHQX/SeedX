use crate::components::section_panel;
use crate::theme::assets::DEMO_PNG;
use seedx::prelude::*;
use seedx_colors::ColorsExt;
use std::sync::Arc;

pub struct MediaPage {
    demo_image: Arc<Image>,
    direction: State<ScrollDirection>,
}

impl Default for MediaPage {
    fn default() -> Self {
        Self {
            demo_image: Arc::new(Image::from_bytes(ImageFormat::Png, DEMO_PNG.to_vec())),
            direction: state(ScrollDirection::Horizontal),
        }
    }
}

impl View for MediaPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let c = cx.theme().colors;
        let p = cx.palette();
        let dir = self.direction.get();

        let swatch_colors = [
            p.blue.s500,
            p.sky.s500,
            p.emerald.s500,
            p.amber.s500,
            p.rose.s500,
            p.violet.s500,
            p.cyan.s500,
            p.indigo.s500,
            p.teal.s500,
            p.orange.s500,
        ];

        column()
            .fill_width()
            .raw(|d| d.min_w_0().flex_shrink_0())
            .gap(16)
            .child(
                section_panel(
                    "ScrollView & ScrollDirection",
                    "Interactive scroll_view(id) switching between Vertical, Horizontal, and Both axes",
                )
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .gap(8)
                        .align_center()
                        .child(
                            button("Vertical")
                                .id("sv-dir-v")
                                .ghost()
                                .active(dir == ScrollDirection::Vertical)
                                .when(dir != ScrollDirection::Vertical, |b| {
                                    b.background(c.accent_soft).bordered(1, c.border)
                                })
                                .on_click(cx, |this| this.direction.set(ScrollDirection::Vertical)),
                        )
                        .child(
                            button("Horizontal")
                                .id("sv-dir-h")
                                .ghost()
                                .active(dir == ScrollDirection::Horizontal)
                                .when(dir != ScrollDirection::Horizontal, |b| {
                                    b.background(c.accent_soft).bordered(1, c.border)
                                })
                                .on_click(cx, |this| this.direction.set(ScrollDirection::Horizontal)),
                        )
                        .child(
                            button("Both")
                                .id("sv-dir-b")
                                .ghost()
                                .active(dir == ScrollDirection::Both)
                                .when(dir != ScrollDirection::Both, |b| {
                                    b.background(c.accent_soft).bordered(1, c.border)
                                })
                                .on_click(cx, |this| this.direction.set(ScrollDirection::Both)),
                        ),
                )
                .child({
                    let mut sv = scroll_view("demo-scroll-view")
                        .direction(dir)
                        .fill_width()
                        .raw(|s| s.max_w(px(640.0)))
                        .height(170)
                        .padding(12)
                        .gap(10)
                        .rounded(8)
                        .background(c.bg)
                        .border(1, c.border);

                    if dir == ScrollDirection::Both {
                        sv = sv.children((0..5).map(|r| {
                            row()
                                .gap(10)
                                .raw(|d| d.flex_shrink_0())
                                .children(swatch_colors.iter().take(6).enumerate().map(
                                    move |(c_idx, col)| {
                                        container()
                                            .width(130)
                                            .height(54)
                                            .raw(|d| d.flex_shrink_0())
                                            .center()
                                            .rounded(8)
                                            .background(*col)
                                            .child(
                                                text(format!("R{} · C{}", r + 1, c_idx + 1))
                                                    .color(Color::WHITE)
                                                    .semibold(),
                                            )
                                    },
                                ))
                        }));
                    } else {
                        sv = sv.children(swatch_colors.into_iter().enumerate().map(|(i, col)| {
                            container()
                                .width(130)
                                .height(64)
                                .raw(|d| d.flex_shrink_0())
                                .center()
                                .rounded(8)
                                .background(col)
                                .child(
                                    text(format!("Item #{}", i + 1))
                                        .color(Color::WHITE)
                                        .semibold(),
                                )
                        }));
                    }
                    sv
                }),
            )
            .child(
                section_panel(
                    "Container & Native GPUI img()",
                    "Arc<Image> styled directly with SeedxStyled (.width, .height, .radius, .bordered) and StyledImage",
                )
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .gap(16)
                        .align_center()
                        .child(
                            column()
                                .gap(6)
                                .align_center()
                                .child(
                                    img(self.demo_image.clone())
                                        .width(120)
                                        .height(90)
                                        .radius(12)
                                        .bordered(1, c.border)
                                        .background(c.bg)
                                        .object_fit(ObjectFit::Contain),
                                )
                                .child(text("ObjectFit::Contain").size(12).muted()),
                        )
                        .child(
                            column()
                                .gap(6)
                                .align_center()
                                .child(
                                    img(self.demo_image.clone())
                                        .width(120)
                                        .height(90)
                                        .radius(12)
                                        .bordered(1, c.border)
                                        .object_fit(ObjectFit::Cover),
                                )
                                .child(text("ObjectFit::Cover").size(12).muted()),
                        )
                        .child(
                            column()
                                .gap(6)
                                .align_center()
                                .child(
                                    img(self.demo_image.clone())
                                        .width(90)
                                        .height(90)
                                        .radius(45)
                                        .bordered(2, c.primary)
                                        .grayscale(true)
                                        .object_fit(ObjectFit::Cover),
                                )
                                .child(text("grayscale(true)").size(12).muted()),
                        ),
                ),
            )
    }
}
