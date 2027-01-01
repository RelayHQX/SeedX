use crate::components::{StatusBar, Toolbar};
use crate::pages::{EditorPage, SettingsPage};
use crate::state::{EditorStore, Route};
use seedx::prelude::*;

pub struct WorkspaceLayout {
    editor: Component<EditorPage>,
    settings: Component<SettingsPage>,
    _subscriptions: Vec<Subscription>,
}

impl WorkspaceLayout {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        Router::init(Route::Editor, cx.cx);
        let mut subs = Vec::new();
        if let Some(sub) = Router::<Route>::observe(cx.cx) {
            subs.push(sub);
        }
        if let Some(store) = Shared::<EditorStore>::global(cx.cx) {
            subs.push(cx.watch(&store));
        }

        Self {
            editor: cx.mount(EditorPage::new),
            settings: cx.mount(|_| SettingsPage),
            _subscriptions: subs,
        }
    }
}

impl View for WorkspaceLayout {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let active = Router::<Route>::current(cx.cx).unwrap_or(Route::Editor);
        let c = cx.theme().colors;

        column()
            .fill()
            .background(c.bg)
            .child(Toolbar::new(active))
            .child(
                div()
                    .flex_1()
                    .size_full()
                    .overflow_hidden()
                    .child(match active {
                        Route::Editor => self.editor.clone().into_any_element(),
                        Route::Settings => self.settings.clone().into_any_element(),
                    }),
            )
            .child(StatusBar)
    }
}
