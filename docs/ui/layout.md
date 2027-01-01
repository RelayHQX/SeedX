# Layout Primitives & `ScrollView` (`seedx_ui`)

Seedx provides composable flex/box wrappers (`Column`, `Row`, `Container`, `ScrollView`) plus spacing helpers (`spacer`, `space`, `pixels`) and the [`SeedxStyled`](styling.md) trait for all `gpui::Styled` elements. All four wrap GPUI `Div` / `Stateful<Div>` and implement GPUI's `Element`, `Styled`, `InteractiveElement`, `ParentElement`, `FluentBuilder`, and `IntoElement`.

## Constructors

| Function | Underlying GPUI | Purpose |
| --- | --- | --- |
| `column()` | `div().flex().flex_col()` | Vertical flex stack |
| `row()` | `div().flex().flex_row()` | Horizontal flex row |
| `container()` | `div()` | General-purpose styled box & surface container |
| `scroll_view(id)` | `div().id(id).flex().flex_col().overflow_y_scroll()` | Scrollable container with `ScrollDirection` (`Vertical`, `Horizontal`, `Both`) |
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
| `.fill_width()` / `.fill_height()` | — | Expands width (`w_full()`) or height (`h_full()`) |
| `.wrap()` | — | Wraps flex children onto multiple lines (`flex_wrap()`) for responsive rows |
| `.min_zero()` | — | Sets `min_w_0().min_h_0()` so flex/scroll outlets shrink cleanly without clipping |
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

## `ScrollView` & `ScrollDirection`

`scroll_view(id)` wraps GPUI's `Stateful<Div>` (implementing `StatefulInteractiveElement`) with Seedx defaults designed for nested desktop layouts:
- **Non-shrinking content**: wraps children in an inner `flex_shrink_0()` container so items keep their natural height/width and scroll cleanly instead of collapsing.
- **Visible active scrollbars**: renders theme-aware, draggable scrollbar thumbs & tracks automatically whenever content overflows (reserving a `10px` gutter).
- **Nested scroll isolation**: stops `ScrollEvent` propagation (`cx.stop_propagation()`) when the hovered `ScrollView` has overflow on an active axis, so scrolling an inner panel does not also scroll the outer page.

| Method | Signature | Description |
| --- | --- | --- |
| `scroll_view(id)` | `impl Into<ElementId> -> ScrollView` | Defaults to `ScrollDirection::Vertical` with visible scrollbars & scroll isolation |
| `.direction(dir)` | `ScrollDirection::Vertical \| Horizontal \| Both` | Sets overflow axis and updates inner content layout |
| `.vertical()` | `self -> Self` | Vertical scrolling (`overflow_y_scroll` + `flex_col`) |
| `.horizontal()` | `self -> Self` | Horizontal scrolling (`overflow_x_scroll` + `flex_row`) |
| `.both()` | `self -> Self` | 2D scrolling (`overflow_scroll`) |
| `.handle(&h)` / `.track_scroll(&h)` | `&ScrollHandle` | Binds an external GPUI `ScrollHandle` (an internal one is persisted automatically otherwise) |
| `.hide_scrollbars()` | `self -> Self` | Hides the built-in visible scrollbar track/thumb and removes the `10px` gutter |
| `.propagate_scroll()` | `self -> Self` | Allows scroll events to bubble up to ancestor scroll views |
| `.restrict_to_axis()` | `self -> Self` | Locks scroll gesture to dominant axis (`restrict_scroll_to_axis`) |

## Example

```rust
scroll_view("gallery")
    .horizontal()
    .height(140)
    .padding(12)
    .gap(12)
    .rounded(10)
    .background(c.surface)
    .border(1, c.border)
    .children(items)
```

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
