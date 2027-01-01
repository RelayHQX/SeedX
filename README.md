# Seedx

A lightweight, ergonomic Rust desktop application framework powered by [GPUI](https://gpui.rs).

> **Seedx makes GPUI applications easier to structure, write and maintain without hiding GPUI or Rust from developers.**

## Installation

Install the **`seedx` CLI** once (you do not need to install the whole workspace or every crate manually — `seedx new` sets up your app with `seedx`):

```bash
cargo install seedx-cli

# Or from this repository:
cargo install --path crates/seedx-cli
```

Create and run a new app:

```bash
seedx new my-app
cd my-app
seedx dev
```

`seedx` is **feature-based** (`default = ["ui", "state"]`) so small apps stay lightweight and don't pull in unused dependencies (`toml`, `image`, `router`, `input`, etc.). Enable features anytime:

```bash
seedx features         # see available features
seedx add router icons # add only what you need
```

If you call an unenabled feature, `seedx dev` and `seedx check` automatically tell you which feature to add.

*(If developing locally against an unpublished checkout of this repo, pass `--path`: `seedx new my-app --path /path/to/this/repo`.)*

## Quick Look

```rust
use seedx::prelude::*;

#[derive(Default)]
struct Home;

impl View for Home {
    fn view(&mut self, _cx: &mut ViewContext<Self>) -> impl IntoElement {
        column()
            .fill()
            .center()
            .gap(16)
            .child(text("Welcome to Seedx").size(28))
            .child(button("Get started"))
    }
}

fn main() {
    App::new()
        .window::<Home>()
        .run();
}
```

## Documentation & Examples

- Full guides & API reference: [docs/README.md](docs/README.md)

```bash
# Run included examples
cargo run -p hello-world
cargo run -p showcase

# Check system dependencies
seedx doctor
```

## Workspace Crates

- `crates/seedx`: Public umbrella crate (`seedx::prelude::*`, `seedx::gpui`)
- `crates/seedx-core`: Application bootstrap, `Plugin` system, `View`/`ViewContext`, reactive `State`/`Shared`/`Derived`, `Router`, and `Seedx.toml` config
- `crates/seedx-ui`: Ergonomic layout primitives (`column`, `row`, `container`, `scroll_view`) and components (`text`, `button`, `input`, `divider`, `badge`, `icon`, `app_icon`)
- `crates/seedx-theme`: Colors, typography, spacing, and dark/light theme presets
- `crates/seedx-colors`: Optional external color palette plugin (`ColorsPlugin` — see [docs/core/plugins.md](docs/core/plugins.md))
- `crates/seedx-macros`: Optional procedural macros
- `crates/seedx-cli`: `seedx` developer CLI (`new`, `dev`, `build`, `check`, `clean`, `generate`, `install`, `uninstall`, `doctor`)
