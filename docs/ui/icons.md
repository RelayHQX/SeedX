# Icons & App Launcher Icon Guide

Seedx supports both **in-app vector/raster icons** (for buttons, toolbars, sidebars, tabs) and **OS window / Linux desktop launcher icons**.

---

## 1. Adding & Using SVG Icons (`icon()`)

Place `.svg` files in `assets/icons/` (keep fills solid like `fill="#000000"` so GPUI can tint them cleanly with your theme color).

### Embed in `src/theme/icons.rs`

```rust
pub const SAVE: &[u8] = include_bytes!("../../assets/icons/save.svg");
pub const FOLDER: &[u8] = include_bytes!("../../assets/icons/folder.svg");
```

### Use Standalone or Inside `button(...)`

```rust
use seedx::prelude::*;
use crate::theme::icons;

// Standalone themed icon (auto-uses Theme::current(cx).colors.text)
icon(icons::FOLDER).size(18)

// Custom or muted color
icon(icons::SAVE).size(16).color(c.primary)
icon(icons::FOLDER).size(14).muted()

// Inside a button (icon + label aligned automatically)
button("Save").icon(icons::SAVE).primary()
```

### Theme Integration

Because `icon(...)` defaults to `Theme::current(cx).colors.text`, switching between `Theme::dark()` and `Theme::light()` automatically updates every icon's color across the entire app.

---

## 2. Adding a PNG App Icon (`app_icon()`)

If you want to display a multi-color PNG image inside your app (e.g. an About dialog):

```rust
pub const APP_ICON: &[u8] = include_bytes!("../../assets/icons/app-icon.png");

app_icon(icons::APP_ICON).size(48).rounded(10)
```

---

## 3. Linux App Launcher & Running-App Taskbar Icon

Desktop environments on Linux handle window/launcher icons in two ways:
- **X11**: Uses `WindowOptions.icon` (`_NET_WM_ICON`).
- **Wayland (KDE Plasma / GNOME)**: Matches `WindowOptions.app_id` (from `[app] identifier` in `Seedx.toml`) against a `.desktop` file in `~/.local/share/applications/<identifier>.desktop` and its icon in `~/.local/share/icons/hicolor/`.

### Step 1: Configure `Seedx.toml`

```toml
[app]
name = "SeedxPad"
version = "0.1.0"
identifier = "dev.seedx.texteditor"
icon = "assets/icons/app-icon.png"
```

### Step 2: Optional X11 Embedded Window Icon

```rust
App::new()
    .icon_png(icons::APP_ICON)
    .run();
```

### Step 3: Auto-Generate Launcher & Install Icon with `seedx install`

Run one command to build your app, copy `[app] icon` into `hicolor`, generate `<identifier>.desktop`, and refresh your desktop menu/taskbar cache (`update-desktop-database` + `kbuildsycoca6`):

```bash
# Inside a Seedx project:
seedx install

# Or from this workspace for an example:
cargo run -p seedx-cli -- install examples/text-editor

# Release build:
cargo run -p seedx-cli -- install examples/text-editor --release
```

To remove the launcher and icon later:

```bash
cargo run -p seedx-cli -- uninstall examples/text-editor
```
