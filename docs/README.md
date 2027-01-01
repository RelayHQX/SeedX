# Seedx Framework Documentation

Welcome to the complete reference for **Seedx** (`0.1.0`), an ergonomic Rust desktop application framework powered by GPUI.

## Guides & Architecture

- [Getting Started](getting-started.md) — First app, running examples, and `seedx-cli` commands
- [Architecture & Large App Structure](architecture.md) — Workspace crates, folder layout, and scaling patterns
- [Configuration (`Seedx.toml`)](configuration.md) — Every `Seedx.toml` key and Rust `WindowOptions` overrides

## Core (`seedx-core`)

- [App & Lifecycle](core/app.md) — `App::new()`, window mounting, `.setup(...)`, and `.window_options(...)`
- [Views & Context](core/view.md) — `View`, `ViewContext`, `Component<V>`, and raw GPUI access
- [State Management](core/state.md) — `State<T>`, `Derived<T>`, `Shared<T>`, and multi-view stores
- [Routing](core/router.md) — Global `Router<R>` with history (`back`/`forward`) and `PathRouter`
- [Platform & Native OS APIs](core/platform.md) — File open/save dialogs, clipboard, keyboard events, and async tasks

## UI & Styling (`seedx-ui`)

- [Layout Primitives](ui/layout.md) — `column()`, `row()`, `container()`, `spacer()`, `space()`
- [Styling Reference](ui/styling.md) — Seedx style builders and full GPUI `Styled` / `InteractiveElement` methods
- [Built-in Components](ui/components.md) — `text`, `button`, `input`, `divider`, `card`, `badge`, `icon`, `app_icon`
- [Icons & App Launcher](ui/icons.md) — Embedding SVG/PNG icons, theming icons, and `seedx install` for Linux launchers/taskbars
- [Custom Components](ui/custom-components.md) — Stateless `RenderOnce` (`seedx::into_element!`) vs stateful `View` (`Component<V>`)

## Theme (`seedx-theme`)

- [Theming & Design Tokens](theme/theming.md) — `Color`, `IntoPx`, `Theme`, `ThemeMode`, `ThemeColors`, and custom palettes
