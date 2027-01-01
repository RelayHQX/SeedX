# State Management (`seedx_core::state`)

Seedx provides three complementary state primitives designed around Rust ownership and GPUI's entity notification model.

## 1. Local State (`State<T>`)

Use `State<T>` inside a single `View` for local UI state (counters, toggles, form fields).

```rust
let count = state(0_i32);   // or State::new(0)
let current = count.get();  // clones T
count.with(|n| *n > 0);     // borrows &T without cloning
count.set(10);
count.update(|n| *n += 1);
```

When mutated inside `button(...).on_click(cx, |this| ...)` or `cx.action(...)` / `cx.listener(...)`, Seedx automatically calls `cx.notify()` so you do not need to call it manually.

## 2. Derived Values (`Derived<T>`)

`Derived<T>` computes values lazily from `State<T>` handles:

```rust
let price = state(10);
let qty = state(3);
let p = price.clone();
let q = qty.clone();

let total = derived(move || p.get() * q.get());
assert_eq!(total.get(), 30);
```

## 3. App-Wide Shared State (`Shared<T>`)

For larger applications (see `examples/text-editor`), use `Shared<T>`, which is backed by a GPUI `Entity<SharedValue<T>>`. Updating `Shared<T>` automatically notifies every view observing it.

### Initialize in `App::setup`

```rust
App::new()
    .setup(|cx| {
        Shared::global_init(EditorStore::initialize(), cx);
        Shared::global_init(EditorPrefs::default(), cx);
    })
    .root(WorkspaceLayout::new)
    .run();
```

### Subscribe in a `View`

```rust
let mut subs = Vec::new();
if let Some(store) = Shared::<EditorStore>::global(cx.cx) {
    subs.push(cx.watch(&store));
}
// Keep `subs: Vec<Subscription>` on the view struct so subscriptions stay active!
```

### Read & Update Anywhere (Buttons, Services, Async Tasks)

```rust
if let Some(store) = Shared::<EditorStore>::global(cx) {
    // Read without cloning:
    let title = store.read(cx).active_buffer().map(|b| b.title.clone());

    // Clone snapshot:
    let snapshot = store.get(cx);

    // Mutate and automatically notify all watching views:
    store.update(cx, |s| s.new_untitled());
}
```
