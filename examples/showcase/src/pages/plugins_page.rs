use crate::components::section_panel;
use crate::state::ShowcaseStore;
use crate::theme::black_white10_theme;
use seedx::prelude::*;
use seedx_colors::{ColorsExt, Palette, ShadePalette};

pub struct PluginsPage {
    _store_sub: Option<Subscription>,
}

impl PluginsPage {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        let _store_sub = Shared::<ShowcaseStore>::global(cx.cx).map(|s| cx.watch(&s));
        Self { _store_sub }
    }
}

impl View for PluginsPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let c = cx.theme().colors;
        let palette = cx.palette();
        let installed = PluginRegistry::current(cx.cx).names().join(", ");
        let store = Shared::<ShowcaseStore>::global(cx.cx)
            .map(|s| s.read(cx.cx).clone())
            .unwrap_or_default();

        let families: [(&str, ShadePalette); 5] = [
            ("blue", palette.blue),
            ("emerald", palette.emerald),
            ("amber", palette.amber),
            ("rose", palette.rose),
            ("violet", palette.violet),
        ];
        let shades: [u16; 7] = [100, 200, 300, 500, 600, 700, 900];
        let active_swatch = store.selected_swatch_color;

        section_panel(
            "PluginRegistry & seedx-colors (ColorsPlugin)",
            "Click any seedx-colors swatch and apply it live, or reset back to pure black + white/10",
        )
        .child(
            column()
                .fill_width()
                .raw(|d| d.min_w_0())
                .gap(12)
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .gap(10)
                        .align_center()
                        .child(badge("Installed Plugins"))
                        .child(text(installed).semibold())
                        .child(spacer())
                        .child(
                            container()
                                .width(18)
                                .height(18)
                                .rounded(4)
                                .background(active_swatch)
                                .border(1, c.border),
                        )
                        .child(
                            text(format!("Selected: {}", store.selected_swatch_name))
                                .size(13)
                                .muted(),
                        ),
                )
                .children(families.into_iter().map(|(name, family)| {
                    row()
                        .fill_width()
                        .wrap()
                        .gap(8)
                        .align_center()
                        .child(container().width(70).child(text(name).size(13).medium()))
                        .children(shades.into_iter().filter_map(move |shade| {
                            let col = family.get(shade)?;
                            let label = format!("{name}-{shade}");
                            Some(
                                div()
                                    .id(SharedString::from(label.clone()))
                                    .width(34)
                                    .height(26)
                                    .radius(6)
                                    .background(col)
                                    .bordered(1, c.border)
                                    .cursor_pointer()
                                    .on_click(move |_, _, cx| {
                                        if let Some(shared) = Shared::<ShowcaseStore>::global(cx) {
                                            shared.update(cx, |s| {
                                                s.selected_swatch_name = label.clone();
                                                s.selected_swatch_color = col;
                                            });
                                        }
                                    }),
                            )
                        }))
                }))
                .child(divider())
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .gap(10)
                        .align_center()
                        .child(
                            button("Apply Swatch to Primary Buttons")
                                .id("apply-swatch-btn")
                                .primary()
                                .bordered(1, c.border)
                                .on_raw_click(move |_, _, cx| {
                                    let next =
                                        black_white10_theme(Palette::current(cx), Some(active_swatch));
                                    cx.set_global(next);
                                    cx.refresh_windows();
                                }),
                        )
                        .child(
                            button("Reset to Black + White/10")
                                .id("reset-bw10-btn")
                                .secondary()
                                .background(c.accent_soft)
                                .bordered(1, c.border)
                                .on_raw_click(|_, _, cx| {
                                    let next = black_white10_theme(Palette::current(cx), None);
                                    cx.set_global(next);
                                    cx.refresh_windows();
                                }),
                        ),
                ),
        )
    }
}
