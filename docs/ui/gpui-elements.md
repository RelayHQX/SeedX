# Native GPUI Elements with Seedx UI DX

Seedx does **not** remake GPUI's built-in elements. Instead, `seedx::prelude::*` exports GPUI's native elements directly (`img`, `svg`, `canvas`, `list`, `uniform_list`, `anchored`, `deferred`, `container_query`, `surface`, animations, input/focus primitives) and provides [`SeedxStyled`](styling.md) for **all** `gpui::Styled` types.

That means you get Seedx's short, type-safe builders (`.width(320)`, `.height(180)`, `.padding(16)`, `.spacing(12)`, `.background(c.surface)`, `.radius(10)`, `.bordered(1, c.border)`, `.fill()`, `.center()`) on **every GPUI element**, not just `column()` / `row()` / `container()` (where `.gap(12)`, `.rounded(8)`, and `.border(1, c)` also work directly).

---

## 1. Images & Image Caching (`img`, `ObjectFit`, `image_cache`)

Use GPUI's `img(...)` directly with local paths, `AssetSource` keys, `https://` URLs, `Arc<Image>`, or `Arc<RenderImage>`:

```rust
use seedx::prelude::*;

fn media_panel(c: &ThemeColors) -> impl IntoElement {
    container()
        .padding(16)
        .rounded(12)
        .background(c.surface)
        .border(1, c.border)
        .child(
            img("assets/cover.png")
                .width(320)
                .height(180)
                .radius(8)
                .object_fit(ObjectFit::Cover)
                .with_loading(|| text("Loading...").muted().into_any_element())
                .with_fallback(|| text("Failed to load image").muted().into_any_element()),
        )
}
```

### Configuring `AssetSource` and `HttpClient` on `App`

Register a GPUI `AssetSource` (for embedded/local asset keys) or `HttpClient` (for remote URLs) directly on `seedx::prelude::App`:

```rust
App::new()
    .assets(MyAssetSource)
    // .http_client(my_http_client)
    .window::<Home>()
    .run();
```

### Caching Decoded Images

Wrap scrollable lists or grids of images in GPUI's `image_cache(retain_all(...))`:

```rust
image_cache(retain_all("gallery-cache")).child(
    scroll_view("gallery").vertical().gap(8).children(items),
)
```

---

## 2. Input, Focus, Key Events, Actions & Native IME

### Styled `Input` + `InputState`

Seedx's `input(id, &state, cx)` implements `gpui::Styled` and `SeedxStyled`, exposes its `FocusHandle`, and supports `.masked(true)`, `.on_change(...)`, and `.on_submit(...)`:

```rust
use seedx::prelude::*;

#[derive(Default)]
struct LoginForm {
    email: InputState,
    password: InputState,
}

impl View for LoginForm {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        column()
            .width(360)
            .gap(12)
            .child(
                input("email", &self.email, cx)
                    .placeholder("you@example.com")
                    .radius(8),
            )
            .child(
                input("password", &self.password, cx)
                    .placeholder("Password")
                    .masked(true)
                    .on_submit(|_val, _cx| {
                        // Submit form on Enter
                    }),
            )
    }
}
```

### Interactive Layout Primitives & Raw GPUI Focus/Input

`Column`, `Row`, and `Container` implement GPUI's `Element` and `InteractiveElement`, so you can attach `.id(...)`, `.track_focus(...)`, `.on_key_down(...)`, `.on_mouse_down(...)`, `.on_click(...)`, `.on_action(...)`, and `.overflow_y_scroll()` directly:

```rust
let focus = cx.focus_handle(); // or store on your View struct

column()
    .id("interactive-panel")
    .fill()
    .padding(16)
    .track_focus(&focus)
    .on_click(move |_, window, cx| focus.focus(window, cx))
    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
        if event.keystroke.key == "escape" {
            // Handle Escape
        }
    }))
```

### Actions, Keybindings & Native IME (`EntityInputHandler`)

All GPUI input primitives are re-exported in `seedx::prelude::*`:
- `actions!(my_app, [Submit, Cancel]);`
- `cx.bind_keys([KeyBinding::new("ctrl-enter", Submit, None)])` inside `App::setup` or `Plugin::setup`
- `EntityInputHandler`, `ElementInputHandler`, `InputHandler`, `TextInputConfiguration`, `UTF16Selection`, and `ClipboardItem` for custom rich-text / IME widgets

---

## 3. Video, Pixel Surfaces & Continuous Frames

GPUI provides two native paths for rendering video and live pixel frames without reinventing element primitives:

1. **macOS / iOS Hardware Surface (`surface`)**:
   On Apple targets (`#[cfg(any(target_os = "macos", target_os = "ios"))]`), GPUI exposes `surface(source)` (`Surface` / `SurfaceSource`) backed by CoreVideo `CVPixelBuffer`s:

   ```rust
   #[cfg(any(target_os = "macos", target_os = "ios"))]
   let video = surface(pixel_buffer)
       .width(640)
       .height(360)
       .object_fit(ObjectFit::Contain);
   ```

2. **Cross-Platform Frame Rendering (`RenderImage` / `canvas`)**:
   On Linux, Windows, and macOS, render decoded video frames via `img(Arc<RenderImage>)` (with `ObjectFit`) or `canvas(...)`, and schedule frame updates with `cx.window.request_animation_frame()` (or `cx.notify()` from a decoder task).

---

## 4. Audio & Realtime Priority Tasks

GPUI does not ship a built-in audio codec/device backend, so audio playback uses dedicated crates (such as `rodio`, `cpal`, or `symphonia`), which you can wire cleanly as a Seedx `Plugin` with `Shared<T>` playback state.

For low-latency audio processing or DSP threads, GPUI provides `Priority::RealtimeAudio` via its background executor:

```rust
cx.background_executor()
    .spawn_with_priority(Priority::RealtimeAudio, async move {
        // Realtime audio processing loop
    })
    .detach();
```

---

## 5. Vector Graphics (`svg`) & Custom Painting (`canvas`)

```rust
// Native GPUI SVG with Seedx sizing
svg()
    .path("icons/waveform.svg")
    .width(24)
    .height(24)
    .text_color(c.primary.to_gpui())

// Native GPUI Canvas for charts, waveforms, timelines, custom shapes
canvas(
    |bounds, _window, _cx| bounds,
    |bounds, _, window, _cx| {
        window.paint_quad(fill(bounds, c.accent_soft.to_gpui()));
    },
)
.width(300)
.height(120)
.radius(8)
.bordered(1, c.border)
```

---

## 6. Virtualized Lists (`uniform_list` & `list`)

For large datasets (thousands of rows) without layout overhead:

```rust
uniform_list("logs", 10_000, |range, _window, _cx| {
    range
        .map(|idx| {
            row()
                .padding_x(12)
                .padding_y(6)
                .child(text(format!("Row #{idx}")))
        })
        .collect()
})
.fill()
.padding(8)
// Stop scroll bubbling if nested inside an outer scroll_view():
.on_scroll(|_, _, cx| cx.stop_propagation())
```

Use `list(ListState, ...)` when items have variable heights.

---

## 7. Overlays (`anchored`, `deferred`), Responsive (`container_query`), and Animations

- **`anchored()` + `deferred(...)`**: Floating popovers, context menus, and tooltips that stay within window bounds and paint above siblings.
- **`container_query(|size, window, cx| ...)`**: Adapts inner layout to the exact measured pixel size assigned by the parent.
- **`AnimationExt::with_animation(...)`**: Smooth frame-driven transitions using `Animation::new(duration)`, `linear`, `ease_in_out`, and `ease_out_quint`.
