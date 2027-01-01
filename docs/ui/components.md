# Built-in Components (`seedx_ui`)

All built-in components automatically read the active `Theme::current(cx)` unless overridden.

> Looking for `img()`, `svg()`, `canvas()`, `uniform_list()`, `list()`, `anchored()`, `surface()`, `EntityInputHandler`, or `Priority::RealtimeAudio`? Seedx re-exports GPUI's native elements directly in `seedx::prelude::*` and applies `SeedxStyled` to all of them — see [Native GPUI Elements & Media](gpui-elements.md).

---

## 1. `text(content)` (`Text`)

Accepts `&'static str`, `String`, `SharedString`, numbers (`u8`..`f64`), `bool`, `State<T>`, and `&State<T>` via `IntoText`.

| Method | Signature | Description |
| --- | --- | --- |
| `text(content)` | `(impl IntoText) -> Text` | Creates a text element (default size: `text_sm`) |
| `.size(v)` | `(impl IntoPx) -> Self` | Font size in pixels |
| `.color(c)` | `(impl Into<Color>) -> Self` | Explicit text color |
| `.muted()` | `(self) -> Self` | Uses `theme.colors.text_muted` |
| `.bold()` | `(self) -> Self` | `FontWeight::BOLD` |
| `.semibold()` | `(self) -> Self` | `FontWeight::SEMIBOLD` |
| `.medium()` | `(self) -> Self` | `FontWeight::MEDIUM` |

---

## 2. `button(label)` (`Button`)

| Method | Signature | Description |
| --- | --- | --- |
| `button(label)` | `(impl Into<SharedString>) -> Button` | Creates a `Primary` button with `ElementId` derived from `label` |
| `.id(id)` | `(impl Into<ElementId>) -> Self` | Overrides `ElementId` (needed if multiple buttons share a label) |
| `.icon(svg_bytes)` | `(&'static [u8]) -> Self` | Renders an embedded SVG icon before the label |
| `.variant(v)` | `(ButtonVariant) -> Self` | `Primary`, `Secondary`, `Ghost`, or `Danger` |
| `.primary()` / `.secondary()` / `.ghost()` / `.danger()` | `(self) -> Self` | Shorthand variant setters |
| `.active(b)` | `(bool) -> Self` | Highlights `Ghost` buttons when active (useful for sidebar nav) |
| `.full_width()` | `(self) -> Self` | Sets `w_full()` |
| `.on_click(cx, f)` | `(&ViewContext<V>, Fn(&mut V)) -> Self` | Runs `f(&mut self)` and auto-notifies the view |
| `.on_click_event(cx, f)` | `(&ViewContext<V>, Fn(&mut V, &ClickEvent, &mut Window, &mut Context<ViewHost<V>>)) -> Self` | Full GPUI click listener with auto-notify |
| `.on_raw_click(f)` | `(Fn(&ClickEvent, &mut Window, &mut gpui::App)) -> Self` | Works outside `ViewContext` (e.g. inside `RenderOnce` components) |

---

## 3. `input(id, &state, cx)` (`Input` + `InputState`)

Interactive single-line text field with focus tracking, caret indicator, masking, callbacks, and full `Styled` / `SeedxStyled` support.

| Type / Method | Signature | Description |
| --- | --- | --- |
| `InputState::default()` | `() -> Self` | Empty input state (`Clone`, works with `#[derive(Default)]`) |
| `InputState::new(s)` | `(impl Into<String>) -> Self` | Pre-filled input state |
| `.get()` / `.set(s)` / `.clear()` | `InputState` | Read, replace, or clear the text value |
| `.state()` | `(&self) -> &State<String>` | Access the underlying `State<String>` |
| `.focus_handle(cx)` / `.focus(window, cx)` / `.is_focused(window)` | `InputState` | Direct GPUI `FocusHandle` interoperability |
| `input(id, &state, cx)` | `(impl Into<ElementId>, &InputState, &ViewContext<V>) -> Input` | Binds the input to `state` and `cx` |
| `.placeholder(s)` | `(impl Into<SharedString>) -> Self` | Placeholder shown when empty |
| `.masked(b)` | `(bool) -> Self` | Masks characters (`•`) for passwords |
| `.on_change(f)` | `(Fn(&str, &mut gpui::App)) -> Self` | Called when text changes via key input |
| `.on_submit(f)` | `(Fn(&str, &mut gpui::App)) -> Self` | Called when `Enter` is pressed |
| `Styled` / `SeedxStyled` | `.width(...)`, `.radius(...)`, `.bordered(...)`, `.bg(...)`, etc. | Style directly with GPUI & Seedx methods |

---

## 4. Surface Boxes (`container()`)

Use [`container()`](layout.md) instead of a separate card widget to build surface boxes, panels, and borders directly:

```rust
let c = cx.theme().colors;

container()
    .padding(20)
    .rounded(10)
    .background(c.surface)
    .border(1, c.border)
    .child(
        column()
            .gap(8)
            .child(text("Panel Title").size(18).semibold())
            .child(text("Built directly with container() + column().").muted()),
    )
```

---

## 5. `badge(label)` (`Badge`)

| Method | Signature | Description |
| --- | --- | --- |
| `badge(label)` | `(impl Into<SharedString>) -> Badge` | Pill-shaped status tag using `accent_soft` & `border` |

---

## 6. `divider()` (`Divider`)

| Method | Signature | Description |
| --- | --- | --- |
| `divider()` | `() -> Divider` | 1px full-width horizontal line |
| `.vertical()` | `(self) -> Self` | 1px full-height vertical line |

---

## 7. `icon(svg_bytes)` & `icon_path(path)` (`Icon`)

Vector SVG icon rendered natively by GPUI with theme-aware default color.

| Method | Signature | Description |
| --- | --- | --- |
| `icon(svg_bytes)` | `(&'static [u8]) -> Icon` | Creates an icon from embedded SVG bytes (`include_bytes!(...)`) |
| `icon_path(path)` | `(impl Into<SharedString>) -> Icon` | Creates an icon from GPUI's `AssetSource` |
| `.size(v)` | `(impl IntoPx) -> Self` | Width & height in pixels (default `16`) |
| `.color(c)` | `(impl Into<Color>) -> Self` | Custom tint color |
| `.muted()` | `(self) -> Self` | Uses `theme.colors.text_muted` |

---

## 8. `app_icon(png_bytes)` (`AppIcon`)

Renders an embedded PNG app icon or raster image using GPUI's `img()`.

| Method | Signature | Description |
| --- | --- | --- |
| `app_icon(png_bytes)` | `(&'static [u8]) -> AppIcon` | Renders PNG bytes (e.g. `include_bytes!(...)`) |
| `.size(v)` | `(impl IntoPx) -> Self` | Width & height in pixels (default `24`) |
| `.rounded(r)` | `(impl IntoPx) -> Self` | Corner radius in pixels |
