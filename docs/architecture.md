# Seedx Architecture

Seedx is a layered Rust application framework over GPUI. It shortens common desktop patterns while keeping `seedx::gpui` and GPUI's native types accessible everywhere.

## 1. Workspace Crates

| Crate | Responsibility |
| --- | --- |
| `crates/seedx` | Public umbrella crate exporting `seedx::prelude::*`, `seedx::gpui`, `seedx::gpui_platform`, `seedx::core`, `seedx::ui`, `seedx::theme`, optional `seedx::macros`, and `seedx::into_element!` |
| `crates/seedx-core` | `App`, `SeedxConfig`, `View`, `ViewContext`, `ViewHost`, `Component<V>`, `State<T>`, `Derived<T>`, `Shared<T>`, `Router<R>`, `PathRouter` |
| `crates/seedx-ui` | Layout primitives (`column`, `row`, `container`, `spacer`, `space`) and components (`text`, `button`, `input`, `divider`, `card`, `badge`) |
| `crates/seedx-theme` | `Color`, `IntoPx`, `Theme`, `ThemeMode`, `ThemeColors` |
| `crates/seedx-macros` | Optional procedural macros behind `features = ["macros"]` |
| `crates/seedx-cli` | Developer CLI (`new`, `dev`, `build`, `check`, `clean`, `generate`, `doctor`) |

## 2. Recommended Large-App Folder Structure

See `examples/dashboard` and `examples/text-editor` for working implementations of this structure:

```plaintext
my-app/
├── Cargo.toml
├── Seedx.toml
├── assets/
│   ├── icons/
│   └── fonts/
└── src/
    ├── main.rs            # Minimal entry calling app::run()
    ├── app.rs             # Loads Seedx.toml, registers Shared<T> globals, mounts root layout
    ├── layouts/           # Persistent window shells (toolbar, sidebar, outlet, status bar)
    ├── pages/             # Full screens (HomePage, EditorPage, SettingsPage)
    ├── components/        # Reusable stateless & stateful UI widgets
    ├── state/             # Route enum, app-wide Shared<T> stores, pure state logic
    ├── services/          # Filesystem, networking, DB, and GPUI platform dialogs/clipboard
    └── theme/             # Custom palette extensions layered over seedx::theme::Theme
```

### Data Flow in Large Apps

1. **`app.rs`** initializes `Shared<T>` stores inside `App::new().setup(|cx| { ... })` and mounts a root layout via `.root(WorkspaceLayout::new)`.
2. **Layouts (`layouts/`)** initialize `Router::init(...)`, observe route changes and shared stores, and render persistent chrome + the active page.
3. **Pages (`pages/`)** hold local `State<T>` / `InputState` or child `Component<V>`s, and read/mutate `Shared<T>` stores.
4. **Services (`services/`)** isolate I/O (`std::fs`, HTTP, DB) and platform integrations (`cx.prompt_for_paths`, `cx.prompt_for_new_path`, clipboard, `cx.reveal_path`).
5. **Components (`components/`)** stay small and focused — stateless `RenderOnce` structs for pure display/controls, or stateful `View`s (like `EditorCanvas`) when owning a `FocusHandle` or complex key handling.
