use crate::state::EditorPrefs;
use seedx::prelude::*;

#[derive(Default)]
pub struct SettingsPage;

impl View for SettingsPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let is_dark = cx.theme().mode == ThemeMode::Dark;
        let prefs = Shared::<EditorPrefs>::global(cx.cx)
            .map(|p| p.get(cx.cx))
            .unwrap_or_default();

        column()
            .fill()
            .padding(24)
            .gap(16)
            .child(text("Editor Settings").size(24).bold())
            .child(
                card()
                    .title("Appearance")
                    .subtitle("Switch theme and editor font size.")
                    .child(
                        row()
                            .gap(8)
                            .child(
                                button("Dark Theme")
                                    .variant(if is_dark {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .on_raw_click(|_, _, cx| {
                                        cx.set_global(Theme::dark());
                                        cx.refresh_windows();
                                    }),
                            )
                            .child(
                                button("Light Theme")
                                    .variant(if !is_dark {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .on_raw_click(|_, _, cx| {
                                        cx.set_global(Theme::light());
                                        cx.refresh_windows();
                                    }),
                            ),
                    )
                    .child(
                        row()
                            .align_center()
                            .gap(10)
                            .child(text(format!("Font size: {} px", prefs.font_size)))
                            .child(button("A-").secondary().on_raw_click(|_, _, cx| {
                                if let Some(p) = Shared::<EditorPrefs>::global(cx) {
                                    p.update(cx, |v| v.font_size = (v.font_size - 1.0).max(10.0));
                                }
                            }))
                            .child(button("A+").secondary().on_raw_click(|_, _, cx| {
                                if let Some(p) = Shared::<EditorPrefs>::global(cx) {
                                    p.update(cx, |v| v.font_size = (v.font_size + 1.0).min(24.0));
                                }
                            })),
                    ),
            )
            .child(
                card()
                    .title("Editor Behavior")
                    .subtitle(
                        "Toggles shared across the entire application via Shared<EditorPrefs>.",
                    )
                    .child(
                        row()
                            .gap(8)
                            .child(
                                button(if prefs.show_line_numbers {
                                    "Line Numbers: ON"
                                } else {
                                    "Line Numbers: OFF"
                                })
                                .secondary()
                                .on_raw_click(|_, _, cx| {
                                    if let Some(p) = Shared::<EditorPrefs>::global(cx) {
                                        p.update(cx, |v| {
                                            v.show_line_numbers = !v.show_line_numbers
                                        });
                                    }
                                }),
                            )
                            .child(
                                button(if prefs.show_sidebar {
                                    "Sidebar: ON"
                                } else {
                                    "Sidebar: OFF"
                                })
                                .secondary()
                                .on_raw_click(|_, _, cx| {
                                    if let Some(p) = Shared::<EditorPrefs>::global(cx) {
                                        p.update(cx, |v| v.show_sidebar = !v.show_sidebar);
                                    }
                                }),
                            ),
                    ),
            )
    }
}
