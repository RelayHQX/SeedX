# seedx-colors

Tailwind-inspired color palette plugin for [Seedx](https://crates.io/crates/seedx).

`seedx-colors` is not built into `seedx` core — add it to your app's `Cargo.toml` and register `ColorsPlugin` on `App::new()`:

```toml
[dependencies]
seedx = "0.1.2"
seedx-colors = "0.1.0"
```

```rust
use seedx::prelude::*;
use seedx_colors::{ColorsExt, ColorsPlugin};

fn main() {
    App::new()
        .plugin(ColorsPlugin::new())
        .window::<Home>()
        .run();
}
```

Inside any `View`:

```rust
let p = cx.palette(); // ColorsExt
container().background(p.slate.s950).border(1, p.blue.s500)
```
