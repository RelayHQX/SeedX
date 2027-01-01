use crate::state::EditorStore;
use crate::theme::{EditorPalette, icons};
use seedx::prelude::*;

pub struct TabBar;

impl RenderOnce for TabBar {
    fn render(self, _window: &mut Window, cx: &mut seedx::gpui::App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = theme.colors;
        let palette = EditorPalette::from_theme(&theme);
        let Some(store) = Shared::<EditorStore>::global(cx) else {
            return row().into_div();
        };
        let snapshot = store.get(cx);

        row()
            .padding_x(8)
            .padding_y(6)
            .gap(6)
            .align_center()
            .background(palette.tab_inactive)
            .raw(|d| d.w_full().border_b_1().border_color(c.border.to_gpui()))
            .children(snapshot.tabs.into_iter().enumerate().map(|(idx, tab)| {
                let is_active = idx == snapshot.active_tab;
                let title = if tab.dirty {
                    format!("● {}", tab.title)
                } else {
                    tab.title
                };
                let tab_bg = if is_active {
                    palette.tab_active
                } else {
                    palette.tab_inactive
                };

                row()
                    .padding_x(10)
                    .padding_y(4)
                    .gap(8)
                    .align_center()
                    .rounded(6)
                    .background(tab_bg)
                    .when(is_active, |el| el.border(1, c.border))
                    .child(
                        div()
                            .id(SharedString::from(format!("tab-select-{}", tab.id)))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .cursor_pointer()
                            .text_xs()
                            .font_weight(if is_active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if is_active {
                                c.text.to_gpui()
                            } else {
                                c.text_muted.to_gpui()
                            })
                            .on_click(move |_, _, cx| {
                                if let Some(store) = Shared::<EditorStore>::global(cx) {
                                    store.update(cx, |s| s.active_tab = idx);
                                }
                            })
                            .child(icon(icons::FILE).size(13).color(if is_active {
                                c.primary
                            } else {
                                c.text_muted
                            }))
                            .child(title),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("tab-close-{}", tab.id)))
                            .cursor_pointer()
                            .text_xs()
                            .text_color(c.text_muted.to_gpui())
                            .hover(move |s| s.text_color(c.danger.to_gpui()))
                            .on_click(move |_, _, cx| {
                                if let Some(store) = Shared::<EditorStore>::global(cx) {
                                    store.update(cx, |s| s.close_tab(idx));
                                }
                            })
                            .child("×"),
                    )
            }))
            .into_div()
    }
}

seedx::into_element!(TabBar);
