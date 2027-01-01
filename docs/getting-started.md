# Getting Started with Seedx

## 1. Install the `seedx` CLI

Install just the CLI (`seedx-cli`) — you don't need to install the other framework crates manually. `seedx new` scaffolds a ready-to-run project that depends only on `seedx`:

```bash
# From crates.io (when published):
cargo install seedx-cli

# Or directly from this repository:
cargo install --path crates/seedx-cli
```

Verify your environment:

```bash
seedx doctor
```

## 2. Create Your First App

```bash
seedx new my-app
cd my-app
seedx dev
```

*(Using an unpublished local checkout of Seedx? Pass `--path /path/to/seedx-repo` to `seedx new`.)*

`seedx new` creates a clean application structure with `Cargo.toml`, `Seedx.toml`, `.cargo/config.toml` (enabling `RUST_FONTCONFIG_DLOPEN = "1"` on Linux), `pages/`, `components/`, `layouts/`, `state/`, `services/`, `theme/`, and `assets/`.

## 3. Minimal Application

```rust
use seedx::prelude::*;

#[derive(Default)]
struct Home {
    count: State<u32>,
}

impl View for Home {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        column()
            .fill()
            .center()
            .gap(16)
            .child(text("Welcome to Seedx").size(28).bold())
            .child(text(self.count.get()))
            .child(
                button("Increment").on_click(cx, |this| {
                    this.count.update(|n| *n += 1);
                }),
            )
    }
}

fn main() {
    App::new()
        .title("My App")
        .size(800.0, 540.0)
        .window::<Home>()
        .run();
}
```

## 4. `seedx` CLI Commands

| Command | Description |
| --- | --- |
| `seedx new <name> [--path <repo>]` | Scaffolds a full multi-folder Seedx project (`Seedx.toml`, `pages/`, `components/`, `layouts/`, `state/`, `services/`, `theme/`) |
| `seedx dev` | Runs `cargo run` and watches `src/`, `crates/`, `examples/`, `Seedx.toml`, and `Cargo.toml` to restart on edits |
| `seedx build` | Runs `cargo build --release` |
| `seedx check` | Runs `cargo check` |
| `seedx clean` | Runs `cargo clean` |
| `seedx generate component <Name>` | Creates a stateless `RenderOnce` component in `src/components/` |
| `seedx generate page <Name>` | Creates a stateful `View` page in `src/pages/` |
| `seedx add <feature...>` | Enables optional Seedx features (`router`, `config`, `icons`, `window-icon`, `input`, `macros`, `full`) in `Cargo.toml` |
| `seedx features` | Lists all available Seedx features and what each provides |
| `seedx install [dir] [--release]` | Builds the app, installs `[app] icon` into `hicolor`, and auto-generates a `.desktop` launcher matching `[app] identifier` |
| `seedx uninstall [dir]` | Removes the installed `.desktop` launcher and app icon |
| `seedx doctor` | Checks `rustc`, `cargo`, `pkg-config`, and Linux GPUI libraries (`fontconfig`, `xkbcommon`, `wayland-client`, `vulkan`) |

## 5. Feature Flags (Keep Small Apps Lightweight)

By default, `seedx` only compiles `ui` and `state` (no `toml`, `image`, `router`, `input`, or `macros`). Enable optional modules only when needed:

```bash
seedx features         # list available features
seedx add router       # enable Router / PathRouter
seedx add icons        # enable SVG icon() and PNG app_icon()
seedx add config       # enable Seedx.toml parsing
```

If you use an unenabled feature, `seedx dev` and `seedx check` detect the missing symbol and tell you which feature to add.

## 6. Run the Included Examples

```bash
# Minimal Seedx 0.1 example
cargo run -p hello-world

# Multi-page dashboard with Router, Shared<T>, Input, and Theme switching
cargo run -p dashboard

# Full native text editor (SeedxPad) with OS file dialogs, clipboard, tabs, and cursor editing
cargo run -p text-editor
```
