use crate::components::{EditorCanvas, FileTree, TabBar};
use crate::state::{EditorPrefs, EditorStore};
use seedx::prelude::*;

pub struct EditorPage {
    canvas: Component<EditorCanvas>,
    _subscriptions: Vec<Subscription>,
}

impl EditorPage {
    pub fn new(cx: &mut Context<ViewHost<Self>>) -> Self {
        let mut subs = Vec::new();
        if let Some(store) = Shared::<EditorStore>::global(cx) {
            subs.push(cx.observe(store.entity(), |_, _, cx| cx.notify()));
        }
        if let Some(prefs) = Shared::<EditorPrefs>::global(cx) {
            subs.push(cx.observe(prefs.entity(), |_, _, cx| cx.notify()));
        }
        let canvas = Component(cx.new(|cx| ViewHost::new(EditorCanvas::new(cx))));
        Self {
            canvas,
            _subscriptions: subs,
        }
    }
}

impl View for EditorPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let show_sidebar = Shared::<EditorPrefs>::global(cx.cx)
            .map(|p| p.read(cx.cx).show_sidebar)
            .unwrap_or(true);
        let workspace_dir = Shared::<EditorStore>::global(cx.cx)
            .map(|s| s.read(cx.cx).workspace_dir.clone())
            .unwrap_or_default();

        row()
            .fill()
            .when(show_sidebar, |el| el.child(FileTree::new(workspace_dir)))
            .child(column().fill().child(TabBar).child(self.canvas.clone()))
    }
}
