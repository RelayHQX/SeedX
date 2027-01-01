use crate::components::section_panel;
use crate::state::ShowcaseStore;
use crate::theme::ShowcasePalette;
use seedx::prelude::*;
use seedx_colors::ColorsExt;

pub struct TextPage {
    local_count: State<u32>,
    _store_sub: Option<Subscription>,
}

impl TextPage {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        let _store_sub = Shared::<ShowcaseStore>::global(cx.cx).map(|s| cx.watch(&s));
        Self {
            local_count: state(1),
            _store_sub,
        }
    }
}

impl View for TextPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let c = theme.colors;
        let p = cx.palette();
        let sp = ShowcasePalette::from_app(&theme, p);
        let shared_clicks = Shared::<ShowcaseStore>::global(cx.cx)
            .map(|s| s.read(cx.cx).shared_clicks)
            .unwrap_or(0);

        section_panel(
            "Text, Badges & Dividers",
            "Live styling variants, local State<u32>, and global Shared<ShowcaseStore>",
        )
            .child(
                column()
                    .fill_width()
                    .gap(12)
                    .child(
                        row()
                            .fill_width()
                            .wrap()
                            .gap(16)
                            .align_center()
                            .child(text("Default text"))
                            .child(text("Medium").medium())
                            .child(text("Semibold").semibold())
                            .child(text("Bold 20px").size(20).bold())
                            .child(text("Muted helper").muted())
                            .child(text("seedx-colors sky").color(p.sky.s400).semibold()),
                    )
                    .child(divider())
                    .child(
                        row()
                            .fill_width()
                            .wrap()
                            .gap(10)
                            .align_center()
                            .child(badge("v0.1.1"))
                            .child(badge("GPUI 0.3"))
                            .child(badge("seedx-colors"))
                            .child(container().height(20).child(divider().vertical()))
                            .child(text("Local State<u32>:"))
                            .child(text(&self.local_count).bold().color(sp.code_accent))
                            .child(
                                button("+1 Local")
                                    .id("text-inc")
                                    .secondary()
                                    .background(c.accent_soft)
                                    .bordered(1, c.border)
                                    .on_click(cx, |this| {
                                        this.local_count.update(|n| *n += 1);
                                    }),
                            )
                            .child(text(format!("Global Shared clicks: {shared_clicks}")).muted().size(13)),
                    ),
            )
    }
}
