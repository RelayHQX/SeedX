use crate::state::AppSession;
use seedx::prelude::*;

#[derive(Default)]
pub struct SettingsPage {
    username_input: InputState,
}

impl View for SettingsPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let is_dark = cx.theme().mode == ThemeMode::Dark;

        column()
            .gap(16)
            .child(
                card()
                    .title("Appearance")
                    .subtitle("Switch between Seedx's Dark and Light themes.")
                    .child(
                        row()
                            .gap(8)
                            .child(
                                button("Dark")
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
                                button("Light")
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
                    ),
            )
            .child(
                card()
                    .title("Shared Session State")
                    .subtitle("Updates Shared<AppSession> and refreshes the sidebar live.")
                    .child(
                        input("username-input", &self.username_input, cx)
                            .placeholder("Enter new username..."),
                    )
                    .child(
                        button("Update Username").on_click_event(cx, |this, _, _, cx| {
                            let next = this.username_input.get();
                            if !next.trim().is_empty()
                                && let Some(session) = Shared::<AppSession>::global(cx)
                            {
                                session.update(cx, |s| s.username = next.trim().to_string());
                                this.username_input.clear();
                            }
                        }),
                    ),
            )
    }
}
