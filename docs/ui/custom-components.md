# Building Custom Components

Seedx supports two styles of custom components, mirroring stateless vs stateful UI building blocks.

## 1. Stateless Components (`RenderOnce` + `seedx::into_element!`)

Use a plain struct + `RenderOnce` for reusable UI pieces that derive their appearance from props or global `Shared<T>` stores (examples: `Toolbar`, `Sidebar`, `TabBar`, `StatusBar`, `FileTree`).

```rust
use seedx::prelude::*;

pub struct UserPill {
    pub name: SharedString,
    pub online: bool,
}

impl RenderOnce for UserPill {
    fn render(self, _window: &mut Window, cx: &mut seedx::gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;

        row()
            .padding_x(10)
            .padding_y(4)
            .gap(8)
            .align_center()
            .rounded(999)
            .background(c.surface)
            .border(1, c.border)
            .child(text(self.name).medium())
            .when(self.online, |el| el.child(badge("Online")))
    }
}

// Implements gpui::IntoElement without needing `gpui` in your Cargo.toml:
seedx::into_element!(UserPill);
```

## 2. Stateful Components (`View` + `Component<V>`)

Use `View` when a component owns local `State<T>`, `FocusHandle`, keyboard handlers, or subscriptions (example: `EditorCanvas` in `examples/text-editor`):

1. Implement `View` on the component struct.
2. Mount it once in the parent with `cx.mount(...)`.
3. Render it inside `.child(self.my_child.clone())`.

```rust
pub struct ParentPage {
    editor: Component<EditorCanvas>,
}

impl ParentPage {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        Self {
            editor: cx.mount(|cx| EditorCanvas::new(cx)),
        }
    }
}

impl View for ParentPage {
    fn view(&mut self, _cx: &mut ViewContext<Self>) -> impl IntoElement {
        column().fill().child(self.editor.clone())
    }
}
```
