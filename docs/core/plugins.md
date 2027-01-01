# Plugins & Extending Seedx (`seedx_core::plugin`)

Seedx includes a lightweight plugin system layered directly on top of GPUI's `App` setup lifecycle.

Instead of bundling every optional feature into `seedx` itself, external crates—such as [`seedx-colors`](../../crates/seedx-colors/src/lib.rs)—plug cleanly into `App::new()` via `.plugin(...)` and `.plugins(...)`.

---

## 1. Using Plugins in an Application

### Example: Using `seedx-colors` as a Plugin

`seedx-colors` is **not** built into `seedx`. Add it to your app's `Cargo.toml`:

```toml
[dependencies]
seedx = "0.1.1"
seedx-colors = "0.1.0" # or path = "../crates/seedx-colors" inside this workspace
```

Register `ColorsPlugin` on `App`:

```rust
use seedx::prelude::*;
use seedx_colors::{ColorsExt, ColorsPlugin};

#[derive(Default)]
struct Home;

impl View for Home {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let colors = cx.palette();

        column()
            .fill()
            .center()
            .gap(12)
            .background(colors.slate.s950)
            .child(text("Styled with seedx-colors").color(colors.sky.s400).size(24))
            .child(
                button("Primary")
                    .background(colors.blue.s600)
                    .hover(|s| s.bg(colors.blue.s500)),
            )
    }
}

fn main() {
    App::new()
        .title("Color Plugin Demo")
        .plugin(ColorsPlugin::new())
        .window::<Home>()
        .run();
}
```

You can also customize `ColorsPlugin` before GPUI starts:

```rust
App::new()
    .plugin(ColorsPlugin::new().customize(|palette| {
        palette.blue.s600 = seedx_colors::hex(0x2563eb);
    }))
    .window::<Home>()
    .run();
```

### Registering Multiple Plugins

Call `.plugin(...)` repeatedly or pass a tuple / custom bundle to `.plugins(...)`:

```rust
App::new()
    .plugins((
        ColorsPlugin::new(),
        MyShortcutsPlugin::default(),
        MyTelemetryPlugin::new(),
    ))
    .window::<Home>()
    .run();
```

### Inspecting Installed Plugins at Runtime

Seedx stores a [`PluginRegistry`] as a GPUI `Global`:

```rust
// Inside a View:
if cx.has_plugin::<ColorsPlugin>() {
    // ...
}

// Anywhere with `&gpui::App`:
let installed = PluginRegistry::is_installed::<ColorsPlugin>(cx);
let names: &[&'static str] = PluginRegistry::current(cx).names();
```

---

## 2. How the Plugin Lifecycle Sits on Top of GPUI

Every [`Plugin`] participates in Seedx's GPUI boot sequence in a deterministic order:

1. **Registration (`App::plugin` / `App::plugins`)**
   - Unique plugins (`Plugin::unique() == true`, the default) are deduplicated by `TypeId`.
   - `Plugin::build(&mut self, app: &mut PluginContext<'_>)` runs immediately before GPUI launches.
   - Any dependency plugins registered via `app.plugin(Dep)` inside `build` are built and queued *before* the parent plugin.
2. **GPUI Startup (`App::run`)**
   - GPUI initializes via `gpui_platform::application().with_quit_mode(...).run(|cx| ...)`.
   - Seedx installs core globals: `Theme`, `SeedxConfig`, and `PluginRegistry`.
   - **Plugin setup phase**: each plugin's `Plugin::setup(&mut self, cx: &mut gpui::App)` and any `PluginContext::setup(...)` hooks run in dependency/registration order.
   - **User setup phase**: hooks passed to `App::setup(|cx| ...)` run after all plugins are initialized.
3. **Window Creation**
   - `WindowOptions` are built from `SeedxConfig` (and optional OS window icon).
   - Plugin `PluginContext::window_options` hooks run in order, followed by user `App::window_options` hooks.
   - The primary window is opened (`.window`, `.window_with`, or `.root`).
4. **Post-Window Ready Phase**
   - `Plugin::ready(&mut self, cx: &mut gpui::App)` and `PluginContext::on_ready` hooks run.
   - User `App::on_ready` hooks run.
   - `cx.activate(true)` brings the app forward.

Because user `.setup(...)` and `.window_options(...)` always run after plugin hooks, your application code can rely on plugin globals being present and can always override plugin defaults.

---

## 3. Writing Your Own Seedx Plugin

### Step 1: Create a Separate Plugin Crate

Create a standalone library crate (e.g. `seedx-myplugin`) that depends only on `seedx` (with `default-features = false` if you don't need built-in UI widgets, or default features if you provide components):

```toml
[package]
name = "seedx-toast"
version = "0.1.0"
edition = "2024"

[dependencies]
seedx = { version = "0.1.1", default-features = false, features = ["state"] }
```

### Step 2: Implement `Plugin` for a Global-State Plugin

Use `Plugin::setup` to install a GPUI `Global` (just like `seedx-colors` installs `Palette`), and optionally expose an extension trait on `ViewContext` and `gpui::App` for ergonomic reads:

```rust
use seedx::gpui::{App, Global};
use seedx::prelude::{Plugin, View, ViewContext};

#[derive(Clone, Debug)]
pub struct AppBrand {
    pub app_name: String,
    pub accent_hex: u32,
}

impl Global for AppBrand {}

pub struct BrandPlugin {
    brand: AppBrand,
}

impl BrandPlugin {
    pub fn new(app_name: impl Into<String>, accent_hex: u32) -> Self {
        Self {
            brand: AppBrand {
                app_name: app_name.into(),
                accent_hex,
            },
        }
    }
}

impl Plugin for BrandPlugin {
    fn name(&self) -> &'static str {
        "seedx-brand"
    }

    fn setup(&mut self, cx: &mut App) {
        cx.set_global(self.brand.clone());
    }
}

/// Optional ergonomic helper so views can call `cx.brand()`.
pub trait BrandExt {
    fn brand(&self) -> Option<&AppBrand>;
}

impl<V: View> BrandExt for ViewContext<'_, '_, '_, V> {
    fn brand(&self) -> Option<&AppBrand> {
        self.try_global::<AppBrand>()
    }
}
```

### Step 3: Reactive Store Plugins (`Shared<T>`)

If views should automatically re-render when plugin state changes, initialize a [`Shared<T>`](state.md) inside `Plugin::setup`:

```rust
use seedx::gpui::App;
use seedx::prelude::{Plugin, Shared, View, ViewContext};

#[derive(Clone, Default)]
pub struct ToastState {
    pub messages: Vec<String>,
}

#[derive(Default)]
pub struct ToastPlugin;

impl Plugin for ToastPlugin {
    fn name(&self) -> &'static str {
        "seedx-toast"
    }

    fn setup(&mut self, cx: &mut App) {
        Shared::global_init(ToastState::default(), cx);
    }
}

pub trait ToastExt {
    fn watch_toasts(&mut self) -> Option<seedx::gpui::Subscription>;
    fn push_toast(&mut self, msg: impl Into<String>);
}

impl<V: View> ToastExt for ViewContext<'_, '_, '_, V> {
    fn watch_toasts(&mut self) -> Option<seedx::gpui::Subscription> {
        let store = Shared::<ToastState>::global(self.cx)?;
        Some(self.watch(&store))
    }

    fn push_toast(&mut self, msg: impl Into<String>) {
        if let Some(store) = Shared::<ToastState>::global(self.cx) {
            store.update(self.cx, |state| state.messages.push(msg.into()));
        }
    }
}
```

### Step 4: Actions, Keybindings & Background Tasks

Because `Plugin::setup` and `Plugin::ready` receive `&mut gpui::App`, GPUI's native action/keybinding APIs and async executor work directly:

```rust
use seedx::gpui::{App, KeyBinding, actions};
use seedx::prelude::Plugin;

actions!(command_palette, [TogglePalette]);

pub struct PalettePlugin {
    shortcut: &'static str,
}

impl Default for PalettePlugin {
    fn default() -> Self {
        Self { shortcut: "ctrl-k" }
    }
}

impl Plugin for PalettePlugin {
    fn name(&self) -> &'static str {
        "command-palette"
    }

    fn setup(&mut self, cx: &mut App) {
        cx.bind_keys([KeyBinding::new(self.shortcut, TogglePalette, None)]);
        cx.on_action(|_: &TogglePalette, _cx| {
            // Toggle shared command palette state here
        });
    }

    fn ready(&mut self, cx: &mut App) {
        // Runs after the primary window opens — safe for post-launch tasks or secondary windows
        cx.spawn(async move |_cx| {
            // Background initialization...
        })
        .detach();
    }
}
```

### Step 5: Configuring `SeedxConfig`, `Theme`, and `WindowOptions` in `Plugin::build`

Use `Plugin::build(&mut self, app: &mut PluginContext<'_>)` when your plugin needs to run *before* GPUI launches:

```rust
use seedx::prelude::{Plugin, PluginContext, Theme};

pub struct FramelessWindowPlugin {
    default_width: f32,
}

impl Plugin for FramelessWindowPlugin {
    fn name(&self) -> &'static str {
        "frameless-window"
    }

    fn build(&mut self, app: &mut PluginContext<'_>) {
        // Adjust SeedxConfig defaults before WindowOptions are generated
        app.config_mut().window.decorations = false;
        if app.config().window.width < self.default_width {
            app.config_mut().window.width = self.default_width;
        }

        // Only set a theme if the user didn't already pass `.theme(...)`
        app.set_default_theme(Theme::dark());

        // Customize GPUI WindowOptions right before opening the window
        app.window_options(|mut opts, _cx| {
            opts.focus = true;
            opts
        });
    }
}
```

### Step 6: Plugin Dependencies, Uniqueness, and Plugin Bundles

#### Declaring Dependencies

Call `app.plugin(...)` inside `Plugin::build`:

```rust
use seedx::prelude::{Plugin, PluginContext};
use seedx_colors::ColorsPlugin;

pub struct DesignSystemPlugin;

impl Plugin for DesignSystemPlugin {
    fn name(&self) -> &'static str {
        "design-system"
    }

    fn build(&mut self, app: &mut PluginContext<'_>) {
        // Safe even if the user also registered `ColorsPlugin` manually:
        // unique plugins are automatically deduplicated by TypeId.
        app.plugin(ColorsPlugin::new());
    }
}
```

#### Allowing Multiple Instances (`unique() -> false`)

By default `Plugin::unique(&self)` returns `true` so a plugin type is only installed once. Override it to return `false` if a plugin can meaningfully be registered multiple times with different configurations (for instance, registering multiple keybinding layers or named loggers).

#### Creating a Reusable Plugin Bundle (`Plugins`)

Implement [`Plugins`] to package several plugins into one `.plugins(...)` call:

```rust
use seedx::prelude::{PluginContext, Plugins};
use seedx_colors::ColorsPlugin;

pub struct StudioPlugins;

impl Plugins for StudioPlugins {
    fn register(self, app: &mut PluginContext<'_>) {
        app.plugin(ColorsPlugin::new());
        // app.plugin(AnotherPlugin::default());
    }
}

// Usage in main.rs:
// App::new().plugins(StudioPlugins).window::<Home>().run();
```

---

## 4. `PluginContext` API Reference

| Method | Description |
| --- | --- |
| `app.plugin(p)` | Registers a dependency plugin `P: Plugin` before the current plugin finishes building |
| `app.plugins(bundle)` | Registers a `Plugins` bundle or tuple of plugins |
| `app.has_plugin::<P>()` | Returns `true` if `P` is already registered |
| `app.config()` / `app.config_mut()` | Inspects or updates `SeedxConfig` before GPUI launches |
| `app.theme()` | Returns `Option<&Theme>` if an explicit theme override has been set |
| `app.set_theme(theme)` | Explicitly sets the app `Theme` |
| `app.set_default_theme(theme)` | Sets `Theme` only if no explicit theme has been chosen yet |
| `app.setup(hook)` | Adds a raw `FnOnce(&mut gpui::App)` hook for this plugin |
| `app.window_options(hook)` | Adds a `FnOnce(WindowOptions, &gpui::App) -> WindowOptions` hook |
| `app.on_ready(hook)` | Adds a `FnOnce(&mut gpui::App)` hook that runs after the main window opens |

---

## 5. Checklist for Publishing a Community Plugin

- Keep the plugin in its own crate (`seedx-<name>`) rather than coupling it into `seedx` core.
- Depend on `seedx` (with minimal features if possible) rather than duplicating `gpui` versions.
- Prefer `unique() -> true` (the default) when your plugin installs a singleton GPUI `Global` or `Shared<T>`.
- Prefer `set_default_theme` over `set_theme` so the host application's `.theme(...)` or `Seedx.toml` choice wins.
- Expose a small extension trait (`*Ext`) for `ViewContext` and `gpui::App` so app code stays concise and idiomatic.
- Document required `Seedx.toml` keys (if any) and include unit tests verifying configuration and state initialization.
