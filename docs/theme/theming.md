# Theming & Design Tokens (`seedx_theme`)

Seedx installs a `Theme` global on startup based on `[ui]` in `Seedx.toml` (or `.theme(...)` on `App`).

## 1. `Color` & `IntoPx`

| Type / Method | Description |
| --- | --- |
| `Color::BLACK`, `Color::WHITE`, `Color::TRANSPARENT` | Built-in color constants |
| `Color::hex(0x1a1e26)` | Opaque RGB color from hex literal |
| `Color::hexa(0x1a1e26cc)` | RGBA color with alpha from hex literal |
| `color.to_gpui()` | Converts to `gpui::Rgba` (also implements `From<Color>` for `Rgba`, `Hsla`, `Fill`) |
| `IntoPx` | Implemented for `i32`, `u32`, `f32`, and `gpui::Pixels` (`gap(12)`, `padding(16.0)`, `size(px(20.))`) |

## 2. `ThemeColors` Tokens

`Theme::current(cx).colors` (or `cx.theme().colors` inside `ViewContext`) provides:

- `bg` — Main window background
- `sidebar` — Sidebar / toolbar / status bar background
- `surface` — Container / input / elevated control background
- `surface_hover` — Hovered surface fill
- `border` — Hairline divider & border color
- `text` — Primary foreground text
- `text_muted` — Secondary / helper text
- `primary` / `primary_hover` — Primary brand action color
- `danger` / `danger_hover` — Destructive action color
- `success` — Positive status color
- `accent_soft` — Subtle active highlight (e.g. active nav item, badge background)

## 3. Built-in Presets & Runtime Switching

- `Theme::dark()`
- `Theme::light()`
- `Theme::from_name("dark" | "light")`

Switch themes dynamically at runtime:

```rust
// Inside a ViewContext:
cx.set_theme(Theme::light());

// Inside a raw GPUI handler (e.g. button.on_raw_click):
cx.set_global(Theme::light());
cx.refresh_windows();
```

## 4. Custom App Palettes & Icons

For domain-specific colors (such as syntax highlighting, editor gutters, or active-line highlights), derive a palette struct from `&Theme` as shown in `examples/text-editor/src/theme/editor_theme.rs`.

If you want a ready-made Tailwind-inspired shade scale (`slate` through `rose`, shades `50..=950`), use the optional `seedx-colors` plugin crate (`App::new().plugin(ColorsPlugin::new())`). See [Plugins & Extending Seedx](../core/plugins.md).

For theme-aware SVG icons (`icon(...)` / `button(...).icon(...)`) and PNG app icons, see [Icons & App Launcher](../ui/icons.md) and `examples/text-editor/src/theme/icons.rs`.
