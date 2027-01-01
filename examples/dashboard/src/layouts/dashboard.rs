use crate::components::Sidebar;
use crate::pages::{CounterPage, HomePage, SettingsPage};
use crate::state::{AppSession, Route};
use seedx::prelude::*;

pub struct DashboardLayout {
    home: Component<HomePage>,
    counter: Component<CounterPage>,
    settings: Component<SettingsPage>,
    _subscriptions: Vec<Subscription>,
}

impl DashboardLayout {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        Router::init(Route::Home, cx.cx);
        let mut subs = Vec::new();
        if let Some(sub) = Router::<Route>::observe(cx.cx) {
            subs.push(sub);
        }
        if let Some(session) = Shared::<AppSession>::global(cx.cx) {
            subs.push(cx.watch(&session));
        }

        Self {
            home: cx.mount(|_| HomePage),
            counter: cx.mount(|_| CounterPage::default()),
            settings: cx.mount(|_| SettingsPage::default()),
            _subscriptions: subs,
        }
    }
}

impl View for DashboardLayout {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let active = Router::<Route>::current(cx.cx).unwrap_or(Route::Home);
        let username = Shared::<AppSession>::global(cx.cx)
            .map(|s| s.get(cx.cx).username)
            .unwrap_or_else(|| "guest".to_string());
        let c = cx.theme().colors;

        row()
            .fill()
            .background(c.bg)
            .child(Sidebar::new(active, username))
            .child(
                column()
                    .fill()
                    .padding(24)
                    .gap(20)
                    .child(
                        row()
                            .justify_between()
                            .align_center()
                            .child(
                                column()
                                    .gap(4)
                                    .child(text(active.label()).size(24).bold())
                                    .child(text(active.subtitle()).muted()),
                            )
                            .child(
                                row()
                                    .gap(8)
                                    .child(button("Back").secondary().on_raw_click(|_, _, cx| {
                                        Router::<Route>::back(cx);
                                    }))
                                    .child(button("Forward").secondary().on_raw_click(
                                        |_, _, cx| {
                                            Router::<Route>::forward(cx);
                                        },
                                    )),
                            ),
                    )
                    .child(divider())
                    .child(match active {
                        Route::Home => self.home.clone().into_any_element(),
                        Route::Counter => self.counter.clone().into_any_element(),
                        Route::Settings => self.settings.clone().into_any_element(),
                    }),
            )
    }
}
