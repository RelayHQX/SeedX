# Configuration (`Seedx.toml`)

`App::new()` automatically reads `./Seedx.toml` if present, or falls back to `SeedxConfig::default()`. You can also load a specific file with `SeedxConfig::from_file(path)`.

## Full Schema & Defaults

```toml
[app]
name = "Seedx App"
version = "0.1.0"
identifier = "com.example.seedxapp"
icon = "assets/icons/app-icon.png"

[window]
title = "Seedx App"
width = 1100.0
height = 720.0
min_width = 640.0
min_height = 480.0
resizable = true
decorations = true
centered = true

[ui]
theme = "dark"       # "dark" or "light"
font = "Inter"

[build]
target = "native"
```

## Field Reference

| Section | Field | Type | Default | Mapped GPUI Behavior |
| --- | --- | --- | --- | --- |
| `[app]` | `name` | `String` | `"Seedx App"` | Fallback window title if `window.title` is empty |
| `[app]` | `version` | `String` | `"0.1.0"` | App metadata |
| `[app]` | `identifier` | `String` | `"com.example.seedxapp"` | `WindowOptions.app_id` (used by Linux/Wayland/X11 desktop grouping) |
| `[app]` | `icon` | `Option<String>` | `None` | Optional path to a PNG icon decoded into `WindowOptions.icon` |
| `[window]` | `title` | `String` | `"Seedx App"` | `WindowOptions.titlebar.title` |
| `[window]` | `width`, `height` | `f32` | `1100.0`, `720.0` | `WindowOptions.window_bounds` initial size |
| `[window]` | `min_width`, `min_height` | `Option<f32>` | `640.0`, `480.0` | `WindowOptions.window_min_size` |
| `[window]` | `resizable` | `bool` | `true` | `WindowOptions.is_resizable` |
| `[window]` | `decorations` | `bool` | `true` | `WindowDecorations::Server` (`true`) or `WindowDecorations::Client` (`false`) |
| `[window]` | `centered` | `bool` | `true` | `Bounds::centered(...)` vs origin `(0, 0)` |
| `[ui]` | `theme` | `String` | `"dark"` | Initial `Theme::dark()` or `Theme::light()` |
| `[ui]` | `font` | `String` | `"Inter"` | `Theme.font` |
| `[build]` | `target` | `String` | `"native"` | Target metadata |

## Accessing Config at Runtime & Rust Overrides

```rust
use seedx::prelude::*;

fn main() {
    let config = SeedxConfig::from_file("examples/dashboard/Seedx.toml")
        .unwrap_or_else(|_| SeedxConfig::load_or_default());

    App::new()
        .config(config)
        .title("Custom Title")
        .size(1200.0, 800.0)
        .window_options(|mut opts, _cx| {
            // Direct access to GPUI's native WindowOptions
            opts.is_minimizable = true;
            opts
        })
        .run();
}
```

Inside GPUI callbacks, read the active config via `SeedxConfig::global(cx)`.
