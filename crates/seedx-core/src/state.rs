use gpui::{App, AppContext as _, Entity, Global};
use parking_lot::RwLock;
use std::sync::Arc;

/// Local reactive state container designed for Seedx views.
///
/// Cloning `State<T>` clones the handle, not the underlying value.
pub struct State<T> {
    inner: Arc<RwLock<T>>,
}

impl<T> Clone for State<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T: Default> Default for State<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> State<T> {
    pub fn new(value: T) -> Self {
        Self {
            inner: Arc::new(RwLock::new(value)),
        }
    }

    /// Reads the value via a closure without cloning.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        let guard = self.inner.read();
        f(&*guard)
    }

    /// Replaces the stored value.
    pub fn set(&self, value: T) {
        *self.inner.write() = value;
    }

    /// Mutates the stored value in place.
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        let mut guard = self.inner.write();
        f(&mut *guard);
    }
}

impl<T: Clone> State<T> {
    /// Returns a cloned snapshot of the current value.
    pub fn get(&self) -> T {
        self.inner.read().clone()
    }
}

/// Convenience constructor matching `let count = state(0);`.
pub fn state<T>(value: T) -> State<T> {
    State::new(value)
}

/// Lazy derived value computed from a closure over `State<T>` or other captured values.
pub struct Derived<T> {
    compute: Box<dyn Fn() -> T>,
}

impl<T> Derived<T> {
    pub fn new(compute: impl Fn() -> T + 'static) -> Self {
        Self {
            compute: Box::new(compute),
        }
    }

    pub fn get(&self) -> T {
        (self.compute)()
    }
}

/// Convenience constructor matching `let total = derived(|| ...);`.
pub fn derived<T>(compute: impl Fn() -> T + 'static) -> Derived<T> {
    Derived::new(compute)
}

/// Internal GPUI entity wrapper holding shared state.
pub struct SharedValue<T>(pub T);

struct GlobalShared<T: 'static>(Entity<SharedValue<T>>);

impl<T: 'static> Global for GlobalShared<T> {}

/// App-wide shared reactive state backed by a GPUI `Entity`.
///
/// Updating `Shared<T>` automatically notifies all subscribed views.
pub struct Shared<T: 'static> {
    entity: Entity<SharedValue<T>>,
}

impl<T: 'static> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self {
            entity: self.entity.clone(),
        }
    }
}

impl<T: 'static> Shared<T> {
    /// Creates a new shared state handle inside the GPUI `App`.
    pub fn new(value: T, cx: &mut App) -> Self {
        Self {
            entity: cx.new(|_| SharedValue(value)),
        }
    }

    /// Initializes `Shared<T>` as a GPUI global if not already present, and returns a handle.
    pub fn global_init(value: T, cx: &mut App) -> Self {
        if let Some(existing) = cx.try_global::<GlobalShared<T>>() {
            return Self {
                entity: existing.0.clone(),
            };
        }
        let shared = Self::new(value, cx);
        cx.set_global(GlobalShared(shared.entity.clone()));
        shared
    }

    /// Retrieves a previously initialized global `Shared<T>`.
    pub fn global(cx: &App) -> Option<Self> {
        cx.try_global::<GlobalShared<T>>().map(|g| Self {
            entity: g.0.clone(),
        })
    }

    /// Borrows the underlying GPUI entity for direct `cx.observe(...)` escape hatches.
    pub fn entity(&self) -> &Entity<SharedValue<T>> {
        &self.entity
    }

    pub fn read<'a>(&self, cx: &'a App) -> &'a T {
        &self.entity.read(cx).0
    }

    pub fn update(&self, cx: &mut App, f: impl FnOnce(&mut T)) {
        self.entity.update(cx, |state, cx| {
            f(&mut state.0);
            cx.notify();
        });
    }

    pub fn set(&self, value: T, cx: &mut App) {
        self.update(cx, |current| *current = value);
    }
}

impl<T: Clone + 'static> Shared<T> {
    pub fn get(&self, cx: &App) -> T {
        self.entity.read(cx).0.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_and_derived_update_cleanly() {
        let price = state(10);
        let qty = state(3);
        let p = price.clone();
        let q = qty.clone();
        let total = derived(move || p.get() * q.get());

        assert_eq!(total.get(), 30);
        qty.update(|n| *n += 2);
        assert_eq!(total.get(), 50);
        price.set(12);
        assert_eq!(total.get(), 60);
    }
}
