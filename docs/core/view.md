# Views & `ViewContext` (`seedx_core::view`)

## The `View` Trait

Any struct implementing `View` can be mounted as a window root or a stateful child `Component<V>`:

```rust
use seedx::prelude::*;

#[derive(Default)]
struct Counter {
    count: State<u32>,
}

impl View for Counter {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        column()
            .gap(12)
            .child(text(self.count.get()).size(24))
            .child(button("Add").on_click(cx, |this| {
                this.count.update(|n| *n += 1);
            }))
    }
}
```

Internally, `ViewHost<V>` adapts any `V: View` to GPUI's `gpui::Render` trait.

## `ViewContext<V>` Fields & Methods

| Member | Type / Signature | Description |
| --- | --- | --- |
| `cx.window` | `&mut gpui::Window` | Raw GPUI window handle |
| `cx.cx` | `&mut gpui::Context<ViewHost<V>>` | Raw GPUI entity context (also derefs to `&gpui::App`) |
| `cx.notify()` | `(&mut self)` | Schedules a re-render of this view |
| `cx.focus_handle()` | `(&self) -> FocusHandle` | Creates a GPUI `FocusHandle` bound to this view's context |
| `cx.viewport_size()` | `(&self) -> Size<Pixels>` | Returns the live window viewport size (updates on resize for responsive layouts) |
| `cx.theme()` | `(&self) -> Theme` | Reads the active `Theme` |
| `cx.set_theme(t)` | `(&mut self, Theme)` | Sets the global `Theme` and refreshes all windows |
| `cx.global::<G>()` | `(&self) -> &G` | Reads a GPUI `Global` installed by the app or a plugin |
| `cx.try_global::<G>()` | `(&self) -> Option<&G>` | Reads a GPUI `Global` if installed |
| `cx.set_global(g)` | `(&mut self, G)` | Installs or replaces a GPUI `Global` |
| `cx.has_plugin::<P>()` | `(&self) -> bool` | Checks whether plugin `P` is installed |
| `cx.mount(build)` | `(&mut self, FnOnce(&mut Context<ViewHost<C>>) -> C) -> Component<C>` | Creates a stateful child `View` entity |
| `cx.mount_view(build)` | `(&mut self, FnOnce(&mut ViewContext<C>) -> C) -> Component<C>` | Creates a stateful child `View` entity using `ViewContext` |
| `cx.watch(&shared)` | `(&mut self, &Shared<T>) -> Subscription` | Subscribes this view to a `Shared<T>` store (store the returned `Subscription` on your view struct) |
| `cx.action(f)` | `(&self, Fn(&mut V) + 'static)` | Produces a click listener that runs `f(&mut self)` and automatically calls `cx.notify()` |
| `cx.listener(f)` | `(&self, Fn(&mut V, &E, &mut Window, &mut Context<ViewHost<V>>) + 'static)` | Produces a typed GPUI event listener and automatically calls `cx.notify()` |

## Embedding Child Views (`Component<V>`)

`Component<V>` wraps `Entity<ViewHost<V>>`, implements `Clone` and `IntoElement`, and preserves child state across parent re-renders:

```rust
pub struct WorkspaceLayout {
    editor: Component<EditorPage>,
}

// Inside WorkspaceLayout::new(cx: &mut ViewContext<Self>):
let editor = cx.mount(EditorPage::new);

// Inside WorkspaceLayout::view(...):
container().fill().child(self.editor.clone())
```
