use crate::view::{View, ViewHost};
use gpui::{AnyElement, App, AppContext as _, Context, Entity, Global, IntoElement, Subscription};
use std::collections::HashMap;

/// Typed reactive router stored globally so any page or component can navigate.
pub struct Router<R: Clone + PartialEq + 'static> {
    history: Vec<R>,
    cursor: usize,
}

struct GlobalRouter<R: Clone + PartialEq + 'static>(Entity<Router<R>>);

impl<R: Clone + PartialEq + 'static> Global for GlobalRouter<R> {}

impl<R: Clone + PartialEq + 'static> Router<R> {
    /// Initializes the global typed router if not already set.
    pub fn init(initial: R, cx: &mut App) -> Entity<Self> {
        if let Some(existing) = cx.try_global::<GlobalRouter<R>>() {
            return existing.0.clone();
        }
        let entity = cx.new(|_| Self {
            history: vec![initial],
            cursor: 0,
        });
        cx.set_global(GlobalRouter(entity.clone()));
        entity
    }

    /// Navigates to `route`, pushing onto history and notifying observers.
    pub fn go(route: R, cx: &mut App) {
        if let Some(global) = cx.try_global::<GlobalRouter<R>>() {
            let entity = global.0.clone();
            entity.update(cx, |router, cx| {
                if router.history.get(router.cursor) == Some(&route) {
                    return;
                }
                router.history.truncate(router.cursor + 1);
                router.history.push(route);
                router.cursor = router.history.len() - 1;
                cx.notify();
            });
        }
    }

    /// Navigates back in history if possible.
    pub fn back(cx: &mut App) -> bool {
        let Some(entity) = cx.try_global::<GlobalRouter<R>>().map(|g| g.0.clone()) else {
            return false;
        };
        entity.update(cx, |router, cx| {
            if router.cursor > 0 {
                router.cursor -= 1;
                cx.notify();
                true
            } else {
                false
            }
        })
    }

    /// Navigates forward in history if possible.
    pub fn forward(cx: &mut App) -> bool {
        let Some(entity) = cx.try_global::<GlobalRouter<R>>().map(|g| g.0.clone()) else {
            return false;
        };
        entity.update(cx, |router, cx| {
            if router.cursor + 1 < router.history.len() {
                router.cursor += 1;
                cx.notify();
                true
            } else {
                false
            }
        })
    }

    /// Returns the active route.
    pub fn current(cx: &App) -> Option<R> {
        cx.try_global::<GlobalRouter<R>>().and_then(|g| {
            let r = g.0.read(cx);
            r.history.get(r.cursor).cloned()
        })
    }

    pub fn can_back(cx: &App) -> bool {
        cx.try_global::<GlobalRouter<R>>()
            .is_some_and(|g| g.0.read(cx).cursor > 0)
    }

    pub fn can_forward(cx: &App) -> bool {
        cx.try_global::<GlobalRouter<R>>().is_some_and(|g| {
            let r = g.0.read(cx);
            r.cursor + 1 < r.history.len()
        })
    }

    /// Subscribes a GPUI view to route changes.
    pub fn observe<V: 'static>(cx: &mut Context<V>) -> Option<Subscription> {
        let entity = cx.try_global::<GlobalRouter<R>>().map(|g| g.0.clone())?;
        Some(cx.observe(&entity, |_, _, cx| cx.notify()))
    }
}

type RouteFactory = Box<dyn Fn(&mut App) -> AnyElement>;

/// String-path router supporting declarative `.route("/path", ...)` definitions.
pub struct PathRouter {
    routes: HashMap<String, RouteFactory>,
    history: Vec<String>,
    cursor: usize,
}

impl Default for PathRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl PathRouter {
    pub fn new() -> Self {
        Self {
            routes: HashMap::new(),
            history: Vec::new(),
            cursor: 0,
        }
    }

    /// Registers a default-constructible [`View`] for `path`.
    pub fn route<V: View + Default>(mut self, path: impl Into<String>) -> Self {
        let path = path.into();
        if self.history.is_empty() {
            self.history.push(path.clone());
        }
        self.routes.insert(
            path,
            Box::new(|cx| {
                let entity = cx.new(|_| ViewHost::new(V::default()));
                entity.into_any_element()
            }),
        );
        self
    }

    /// Navigates to a registered path.
    pub fn navigate(&mut self, path: impl Into<String>) -> bool {
        let path = path.into();
        if !self.routes.contains_key(&path) {
            return false;
        }
        if self.history.get(self.cursor) == Some(&path) {
            return true;
        }
        self.history.truncate(self.cursor + 1);
        self.history.push(path);
        self.cursor = self.history.len() - 1;
        true
    }

    pub fn current(&self) -> Option<&str> {
        self.history.get(self.cursor).map(String::as_str)
    }

    pub fn back(&mut self) -> bool {
        if self.cursor > 0 {
            self.cursor -= 1;
            true
        } else {
            false
        }
    }

    pub fn forward(&mut self) -> bool {
        if self.cursor + 1 < self.history.len() {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    /// Renders the currently active route's view element, if registered.
    pub fn render_current(&self, cx: &mut App) -> Option<AnyElement> {
        let path = self.current()?;
        self.routes.get(path).map(|factory| factory(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::ViewContext;
    use gpui::div;

    #[derive(Default)]
    struct DummyPage;
    impl View for DummyPage {
        fn view(&mut self, _cx: &mut ViewContext<Self>) -> impl IntoElement {
            div()
        }
    }

    #[test]
    fn path_router_tracks_history() {
        let mut router = PathRouter::new()
            .route::<DummyPage>("/")
            .route::<DummyPage>("/settings")
            .route::<DummyPage>("/about");

        assert_eq!(router.current(), Some("/"));
        assert!(!router.back());

        assert!(router.navigate("/settings"));
        assert_eq!(router.current(), Some("/settings"));

        assert!(router.navigate("/about"));
        assert_eq!(router.current(), Some("/about"));

        assert!(router.back());
        assert_eq!(router.current(), Some("/settings"));

        assert!(router.forward());
        assert_eq!(router.current(), Some("/about"));

        assert!(!router.navigate("/missing"));
    }
}
