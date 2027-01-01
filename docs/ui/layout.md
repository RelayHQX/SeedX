# Layout Primitives (`seedx_ui::layout`)

Seedx provides three composable flex/box wrappers (`Column`, `Row`, `Container`) plus spacing helpers (`spacer`, `space`, `pixels`). All three wrap `gpui::Div` and implement GPUI's `Styled`, `ParentElement`, `FluentBuilder`, and `IntoElement`.

## Constructors

| Function | Underlying GPUI | Purpose |
| --- | --- | --- |
| `column()` | `div().flex().flex_col()` | Vertical flex stack |
| `row()` | `div().flex().flex_row()` | Horizontal flex row |
| `container()` | `div()` | General-purpose styled box |
| `spacer()` | `div().flex_1()` | Flexible spacer pushing siblings apart |
| `space(size)` | `div().w(px).h(px)` | Fixed empty spacing box |
| `pixels(val)` | `val.into_px()` | Converts `i32`, `u32`, `f32`, or `Pixels` into `gpui::Pixels` |

## Shared Properties on `Column`, `Row`, and `Container`

| Method | Argument Type | Effect |
| --- | --- | --- |
| `.gap(v)` | `impl IntoPx` | Gap between children (`width` & `height` gap) |
| `.padding(v)` | `impl IntoPx` | Uniform padding on all 4 sides |
| `.padding_x(v)` | `impl IntoPx` | Left & right padding |
| `.padding_y(v)` | `impl IntoPx` | Top & bottom padding |
| `.fill()` | — | Expands to `size_full()` (`100%` width & height) |
| `.width(v)` | `impl IntoPx` | Fixed width in pixels |
| `.height(v)` | `impl IntoPx` | Fixed height in pixels |
| `.center()` | — | Centers children on both axes (`items_center().justify_center()`) |
| `.align_center()` | — | Centers children along the cross axis (`items_center()`) |
| `.justify_between()` | — | Distributes children with space between (`justify_between()`) |
| `.background(color)` | `impl Into<Color>` | Sets background color |
| `.rounded(r)` | `impl IntoPx` | Sets uniform corner radius on all 4 corners |
| `.border(w, color)` | `impl IntoPx`, `impl Into<Color>` | Sets uniform border width and border color |
| `.child(el)` | `impl IntoElement` | Appends one child (via `ParentElement`) |
| `.children(iter)` | `impl IntoIterator<Item = E>` | Appends multiple children (via `ParentElement`) |
| `.when(cond, f)` | `bool`, `FnOnce(Self) -> Self` | Conditional rendering (via `FluentBuilder`) |
| `.when_else(cond, t, e)` | `bool`, closures | Branching rendering (via `FluentBuilder`) |
| `.when_some(opt, f)` | `Option<T>`, `FnOnce(Self, T) -> Self` | Conditional unwrap rendering (via `FluentBuilder`) |
| `.raw(f)` | `FnOnce(Div) -> Div` | Escape hatch to apply raw GPUI `Div` methods (e.g. `.border_r_1()`, `.hover(...)`) |
| `.into_div()` | — | Unwraps into the underlying `gpui::Div` |

## Example

```rust
column()
    .fill()
    .padding(24)
    .gap(16)
    .background(c.bg)
    .child(
        row()
            .justify_between()
            .align_center()
            .child(text("Header").size(24).bold())
            .child(button("Action")),
    )
    .when(show_body, |ui| {
        ui.child(container().padding(16).rounded(8).background(c.surface).child(text("Body")))
    })
```
