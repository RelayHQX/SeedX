# Routing (`seedx_core::router`)

Seedx provides two routers so you can choose compile-time typed routes or string-path routes—or skip routing entirely for single-window utilities.

## 1. Typed `Router<R>` (Recommended for Multi-Page Apps)

`Router<R>` maintains navigation history (`back` / `forward`) as a GPUI global entity.

### Define Routes

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Editor,
    Settings,
}
```

### Initialize & Observe in Your Layout

```rust
Router::init(Route::Editor, cx.cx);
let sub = Router::<Route>::observe(cx.cx); // store Subscription on the layout struct
```

### Navigate from Anywhere

```rust
Router::go(Route::Settings, cx);
Router::<Route>::back(cx);
Router::<Route>::forward(cx);

let active = Router::<Route>::current(cx).unwrap_or(Route::Editor);
let can_go_back = Router::<Route>::can_back(cx);
let can_go_forward = Router::<Route>::can_forward(cx);
```

## 2. String-Based `PathRouter`

For declarative path mapping:

```rust
let mut router = PathRouter::new()
    .route::<HomePage>("/")
    .route::<SettingsPage>("/settings");

router.navigate("/settings");
router.back();
router.forward();
let current: Option<&str> = router.current();
```

Call `router.render_current(cx)` inside a view/layout to render the active route's `AnyElement`.
