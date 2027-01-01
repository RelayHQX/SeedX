use crate::state::Route;
use seedx::prelude::*;

#[derive(Default)]
pub struct HomePage;

impl View for HomePage {
    fn view(&mut self, _cx: &mut ViewContext<Self>) -> impl IntoElement {
        column().gap(16).child(
            card()
                .title("Welcome to Seedx")
                .subtitle("Ergonomic Rust desktop apps powered by GPUI.")
                .child(
                    row()
                        .gap(8)
                        .child(badge("GPUI 0.3"))
                        .child(badge("Zero JSX"))
                        .child(badge("Full Escape Hatch")),
                )
                .child(
                    row()
                        .gap(10)
                        .child(
                            button("Open Counter")
                                .primary()
                                .on_raw_click(|_, _, cx| Router::go(Route::Counter, cx)),
                        )
                        .child(
                            button("Open Settings")
                                .secondary()
                                .on_raw_click(|_, _, cx| Router::go(Route::Settings, cx)),
                        ),
                ),
        )
    }
}
