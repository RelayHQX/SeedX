use crate::state::Route;
use seedx::prelude::*;

pub struct Sidebar {
    active: Route,
    username: SharedString,
}

impl Sidebar {
    pub fn new(active: Route, username: impl Into<SharedString>) -> Self {
        Self {
            active,
            username: username.into(),
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, cx: &mut seedx::gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;

        column()
            .width(220)
            .padding(16)
            .gap(14)
            .background(c.sidebar)
            .raw(|d| d.h_full().border_r_1().border_color(c.border.to_gpui()))
            .child(
                column()
                    .gap(2)
                    .child(text("Seedx Dashboard").size(16).semibold())
                    .child(text(format!("Signed in as {}", self.username)).muted()),
            )
            .child(divider())
            .child(
                column()
                    .gap(4)
                    .children(Route::ALL.iter().copied().map(|r| {
                        button(r.label())
                            .ghost()
                            .active(r == self.active)
                            .full_width()
                            .on_raw_click(move |_, _, cx| Router::go(r, cx))
                    })),
            )
            .child(spacer())
            .child(text("Seedx 0.1 • GPUI 0.3").muted())
    }
}

seedx::into_element!(Sidebar);
