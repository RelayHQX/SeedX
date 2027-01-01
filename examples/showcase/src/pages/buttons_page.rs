use crate::components::section_panel;
use crate::state::ShowcaseStore;
use crate::theme::assets::{BOOK_SVG, DEMO_PNG, SPARK_SVG};
use seedx::prelude::*;
use seedx_colors::ColorsExt;

pub struct ButtonsPage {
    _store_sub: Option<Subscription>,
}

impl ButtonsPage {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        let _store_sub = Shared::<ShowcaseStore>::global(cx.cx).map(|s| cx.watch(&s));
        Self { _store_sub }
    }
}

impl View for ButtonsPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let c = cx.theme().colors;
        let p = cx.palette();
        let clicks = Shared::<ShowcaseStore>::global(cx.cx)
            .map(|s| s.read(cx.cx).shared_clicks)
            .unwrap_or(0);

        section_panel(
            "Buttons & Icons (Black + White/10)",
            "All buttons styled with white/10 over pure black (#000000), plus SVG icons and PNG app_icon",
        )
        .child(
            column()
                .fill_width()
                .gap(14)
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .gap(10)
                        .align_center()
                        .child(
                            button("Primary (white/10)")
                                .primary()
                                .bordered(1, c.border)
                                .on_raw_click(|_, _, cx| {
                                    if let Some(store) = Shared::<ShowcaseStore>::global(cx) {
                                        store.update(cx, |s| s.shared_clicks += 1);
                                    }
                                }),
                        )
                        .child(
                            button("Secondary")
                                .secondary()
                                .background(c.accent_soft)
                                .bordered(1, c.border)
                                .on_raw_click(|_, _, cx| {
                                    if let Some(store) = Shared::<ShowcaseStore>::global(cx) {
                                        store.update(cx, |s| s.shared_clicks += 1);
                                    }
                                }),
                        )
                        .child(button("Ghost").ghost().bordered(1, c.border))
                        .child(button("Ghost Active").ghost().active(true))
                        .child(button("Danger").danger().bordered(1, c.border))
                        .child(
                            button("With Icon")
                                .icon(SPARK_SVG)
                                .primary()
                                .bordered(1, c.border),
                        ),
                )
                .child(
                    button("Reset Shared Clicks (.full_width())")
                        .secondary()
                        .full_width()
                        .background(c.accent_soft)
                        .bordered(1, c.border)
                        .on_raw_click(|_, _, cx| {
                            if let Some(store) = Shared::<ShowcaseStore>::global(cx) {
                                store.update(cx, |s| s.shared_clicks = 0);
                            }
                        }),
                )
                .child(divider())
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .gap(16)
                        .align_center()
                        .padding(12)
                        .rounded(8)
                        .background(c.bg)
                        .border(1, c.border)
                        .child(icon(SPARK_SVG).size(16))
                        .child(icon(SPARK_SVG).size(22).muted())
                        .child(icon(BOOK_SVG).size(26).color(p.amber.s400))
                        .child(app_icon(DEMO_PNG).size(32).rounded(8))
                        .child(app_icon(DEMO_PNG).size(40).rounded(20))
                        .child(text(format!("Global shared clicks: {clicks}")).muted().size(13)),
                ),
        )
    }
}
