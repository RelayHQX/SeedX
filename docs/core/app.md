# `App` & Application Lifecycle (`seedx_core::App`)

`seedx::prelude::App` wraps GPUI's platform initialization, global `Theme` & `SeedxConfig` setup, and primary window creation.

## Builder Methods

| Method | Signature | Description |
| --- | --- | --- |
| `App::new()` | `() -> Self` | Creates an app builder and loads `./Seedx.toml` if present |
| `.config(cfg)` | `(SeedxConfig) -> Self` | Supplies a custom `SeedxConfig` |
| `.title(t)` | `(impl Into<String>) -> Self` | Overrides `window.title` |
| `.size(w, h)` | `(f32, f32) -> Self` | Overrides `window.width` and `window.height` |
| `.theme(theme)` | `(Theme) -> Self` | Overrides `[ui] theme` from `Seedx.toml` |
| `.icon_png(bytes)` | `(&[u8]) -> Self` | Decodes embedded PNG bytes as the OS window icon (`WindowOptions.icon`) |
| `.icon_path(path)` | `(impl AsRef<Path>) -> Self` | Loads a PNG file from disk as the OS window icon |
| `.quit_mode(mode)` | `(gpui::QuitMode) -> Self` | Sets GPUI's `QuitMode` (default: `QuitMode::LastWindowClosed`) |
| `.setup(hook)` | `(impl FnOnce(&mut gpui::App) + 'static) -> Self` | Runs raw GPUI setup before opening the window (register `Shared<T>`, keybindings, actions, globals) |
| `.window_options(hook)` | `(impl FnOnce(WindowOptions, &gpui::App) -> WindowOptions + 'static) -> Self` | Mutates GPUI `WindowOptions` right before opening the window |
| `.window::<V>()` | `<V: View + Default>() -> Self` | Mounts a `Default`-constructible root `View` |
| `.window_with(build)` | `(impl FnOnce(&mut Window, &mut Context<ViewHost<V>>) -> V) -> Self` | Mounts a root `View` with raw GPUI `Window` & `Context` |
| `.root(build)` | `(impl FnOnce(&mut ViewContext<V>) -> V) -> Self` | Mounts a root `View` using Seedx's `ViewContext` |
| `.run()` | `(self)` | Starts the GPUI event loop |

## Example with Globals & Custom Window Options

```rust
use seedx::prelude::*;

fn main() {
    App::new()
        .title("SeedxPad")
        .size(1200.0, 780.0)
        .setup(|cx| {
            Shared::global_init(MyStore::default(), cx);
        })
        .window_options(|mut opts, _| {
            opts.focus = true;
            opts
        })
        .root(WorkspaceLayout::new)
        .run();
}
```
