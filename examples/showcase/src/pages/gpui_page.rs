use crate::components::section_panel;
use crate::theme::ShowcasePalette;
use seedx::prelude::*;
use seedx_colors::ColorsExt;

#[derive(Default)]
pub struct GpuiPage {
    show_popover: State<bool>,
}

impl View for GpuiPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let c = theme.colors;
        let p = cx.palette();
        let sp = ShowcasePalette::from_app(&theme, p);
        let show_popover = self.show_popover.get();
        let stacked = cx.viewport_size().width < px(1140.0);

        let left_panel = container()
            .raw(|d| d.min_w_0())
            .when(stacked, |el| el.fill_width())
            .when(!stacked, |el| el.raw(|d| d.flex_1()))
            .child(
                section_panel(
                    "GPUI canvas() & container_query()",
                    "Custom quad painting + responsive size readout",
                )
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .gap(14)
                        .align_center()
                        .child(
                            canvas(
                                |bounds, _, _| bounds,
                                move |bounds, _, window, _| {
                                    window.paint_quad(fill(bounds, sp.chart_bg.to_gpui()));
                                    let bar_w = bounds.size.width / 5.0;
                                    let heights = [0.4, 0.75, 0.55, 0.9, 0.65];
                                    let colors = [
                                        p.blue.s500,
                                        p.sky.s400,
                                        p.emerald.s500,
                                        p.violet.s500,
                                        p.amber.s500,
                                    ];
                                    for (i, (ratio, col)) in
                                        heights.iter().zip(colors).enumerate()
                                    {
                                        let h = bounds.size.height * *ratio;
                                        let bar = Bounds::new(
                                            Point::new(
                                                bounds.origin.x + bar_w * i as f32 + px(4.0),
                                                bounds.origin.y + bounds.size.height - h,
                                            ),
                                            Size::new(bar_w - px(8.0), h),
                                        );
                                        window.paint_quad(fill(bar, col.to_gpui()));
                                    }
                                },
                            )
                            .width(210)
                            .height(100)
                            .radius(8)
                            .bordered(1, c.border),
                        )
                        .child(
                            container()
                                .fill_width()
                                .max_width(240)
                                .height(100)
                                .rounded(8)
                                .border(1, c.border)
                                .background(c.bg)
                                .child(container_query(move |size, _, _| {
                                    column().fill().center().padding(8).child(
                                        text(format!(
                                            "Measured: {:.0} x {:.0}px",
                                            f32::from(size.width),
                                            f32::from(size.height)
                                        ))
                                        .size(12)
                                        .muted(),
                                    )
                                })),
                        ),
                ),
            );

        let right_panel = container()
            .raw(|d| d.min_w_0())
            .when(stacked, |el| el.fill_width())
            .when(!stacked, |el| el.raw(|d| d.flex_1()))
            .child(
                section_panel(
                    "Virtualized uniform_list() & Overlay",
                    "500 rows rendered lazily + deferred(anchored()) toggle",
                )
                .child(
                    column()
                        .fill_width()
                        .raw(|d| d.min_w_0())
                        .gap(10)
                        .child(
                            container()
                                .fill_width()
                                .height(110)
                                .rounded(8)
                                .border(1, c.border)
                                .background(c.bg)
                                .child(
                                    uniform_list("demo-uniform-list", 500, move |range, _, _| {
                                        range
                                            .map(|i| {
                                                row()
                                                    .padding_x(10)
                                                    .padding_y(4)
                                                    .justify_between()
                                                    .child(
                                                        text(format!("Virtualized Row #{i}"))
                                                            .size(12),
                                                    )
                                                    .child(badge("GPUI"))
                                            })
                                            .collect()
                                    })
                                    .fill()
                                    .padding(4)
                                    .on_scroll(|_, _, cx| cx.stop_propagation()),
                                ),
                        )
                        .child(
                            row()
                                .fill_width()
                                .wrap()
                                .gap(10)
                                .align_center()
                                .child(
                                    button(if show_popover {
                                        "Hide Anchored Overlay"
                                    } else {
                                        "Show Anchored Overlay"
                                    })
                                    .secondary()
                                    .background(c.accent_soft)
                                    .bordered(1, c.border)
                                    .on_click(cx, |this| {
                                        this.show_popover.update(|v| *v = !*v);
                                    }),
                                )
                                .when(show_popover, |r| {
                                    r.child(deferred(
                                        anchored().child(
                                            container()
                                                .padding(10)
                                                .rounded(8)
                                                .background(c.surface_hover)
                                                .border(1, Color::WHITE)
                                                .child(
                                                    text("Rendered via deferred(anchored())")
                                                        .size(12),
                                                ),
                                        ),
                                    ))
                                }),
                        ),
                ),
            );

        if stacked {
            column()
                .fill_width()
                .raw(|d| d.min_w_0().flex_shrink_0())
                .gap(16)
                .child(left_panel)
                .child(right_panel)
                .into_any_element()
        } else {
            row()
                .fill_width()
                .raw(|d| d.min_w_0().flex_shrink_0())
                .gap(16)
                .child(left_panel)
                .child(right_panel)
                .into_any_element()
        }
    }
}
