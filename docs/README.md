# Seedx Framework Documentation

Welcome to the complete reference for **Seedx** (`0.1.0`), an ergonomic Rust desktop application framework powered by GPUI.

## Guides & Architecture

- [Getting Started](getting-started.md) — First app, running examples, and `seedx-cli` commands
- [Architecture & Large App Structure](architecture.md) — Workspace crates, folder layout, and scaling patterns
- [Configuration (`Seedx.toml`)](configuration.md) — Every `Seedx.toml` key and Rust `WindowOptions` overrides

## Core (`seedx-core`)

- [App & Lifecycle](core/app.md) — `App::new()`, window mounting, `.plugin(...)`, `.setup(...)`, and `.window_options(...)`
- [Plugins & Extending Seedx](core/plugins.md) — Using plugins (`seedx-colors`) and authoring custom plugins on top of GPUI setup
- [Views & Context](core/view.md) — `View`, `ViewContext`, `Component<V>`, and raw GPUI access
- [State Management](core/state.md) — `State<T>`, `Derived<T>`, `Shared<T>`, and multi-view stores
- [Routing](core/router.md) — Global `Router<R>` with history (`back`/`forward`) and `PathRouter`
- [Platform & Native OS APIs](core/platform.md) — File open/save dialogs, clipboard, keyboard events, and async tasks

## UI & Styling (`seedx-ui`)

- [Layout Primitives & ScrollView](ui/layout.md) — `column()`, `row()`, `container()`, `scroll_view()`, `ScrollDirection`, `spacer()`, `space()`
- [Styling Reference](ui/styling.md) — Seedx style builders and full GPUI `Styled` / `InteractiveElement` methods
- [Built-in Components](ui/components.md) — `text`, `button`, `input`, `divider`, `badge`, `icon`, `app_icon`
- [Native GPUI Elements & Media](ui/gpui-elements.md) — Using GPUI `img`, `svg`, `canvas`, `list`, `uniform_list`, `surface`, input/IME, and realtime audio directly with Seedx DX
- [Icons & App Launcher](ui/icons.md) — Embedding SVG/PNG icons, theming icons, and `seedx install` for Linux launchers/taskbars
- [Custom Components](ui/custom-components.md) — Stateless `RenderOnce` (`seedx::into_element!`) vs stateful `View` (`Component<V>`)

## Theme (`seedx-theme`)

- [Theming & Design Tokens](theme/theming.md) — `Color`, `IntoPx`, `Theme`, `ThemeMode`, `ThemeColors`, and custom palettes
