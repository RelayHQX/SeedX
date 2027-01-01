use crate::state::{Section, ShowcaseStore};
use seedx::prelude::*;

pub struct StatusFooter {
    pub section: Section,
}

impl RenderOnce for StatusFooter {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;
        let store = Shared::<ShowcaseStore>::global(cx)
            .map(|s| s.read(cx).clone())
            .unwrap_or_default();
        let plugins = PluginRegistry::current(cx).names().join(", ");

        row()
            .fill_width()
            .wrap()
            .padding_x(20)
            .padding_y(10)
            .gap(10)
            .align_center()
            .background(c.sidebar)
            .raw(move |d| {
                d.flex_shrink_0()
                    .border_t_1()
                    .border_color(c.border.to_gpui())
            })
            .child(badge(self.section.label()))
            .child(
                text(format!("Shared clicks: {}", store.shared_clicks))
                    .size(12)
                    .muted(),
            )
            .child(text(format!("Plugins: [{plugins}]")).size(12).muted())
            .child(spacer())
            .when_some(store.last_docs_opened, |r, path| {
                r.child(text(format!("Opened: {path}")).size(12).muted())
            })
            .child(
                row()
                    .gap(6)
                    .align_center()
                    .child(
                        container()
                            .width(12)
                            .height(12)
                            .rounded(3)
                            .background(store.selected_swatch_color)
                            .border(1, c.border),
                    )
                    .child(text(store.selected_swatch_name).size(12).muted()),
            )
    }
}

seedx::into_element!(StatusFooter);
