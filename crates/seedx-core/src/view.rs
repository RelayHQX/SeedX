#[cfg(feature = "state")]
use crate::state::Shared;
use gpui::{App, AppContext as _, Context, Entity, IntoElement, Render, Subscription, Window};
use seedx_theme::Theme;

/// Primary view trait for Seedx applications.
///
/// Implement `View` on any struct to define its UI, while retaining full access
/// to GPUI's `Window` and `Context` through [`ViewContext`].
pub trait View: Sized + 'static {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement;
}

/// GPUI `Render` adapter hosting a Seedx [`View`].
pub struct ViewHost<V: View> {
    pub inner: V,
    _subscriptions: Vec<Subscription>,
}

impl<V: View> ViewHost<V> {
    pub fn new(inner: V) -> Self {
        Self {
            inner,
            _subscriptions: Vec::new(),
        }
    }

    /// Keeps a subscription alive for the lifetime of this view.
    pub fn keep_subscription(&mut self, sub: Subscription) {
        self._subscriptions.push(sub);
    }
}

impl<V: View> Render for ViewHost<V> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let mut view_cx = ViewContext { window, cx };
        self.inner.view(&mut view_cx).into_any_element()
    }
}

/// Handle to a mounted stateful child [`View`] that can be placed directly inside `.child(...)`.
pub struct Component<V: View>(pub Entity<ViewHost<V>>);

impl<V: View> Clone for Component<V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<V: View> IntoElement for Component<V> {
    type Element = <Entity<ViewHost<V>> as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        self.0.into_element()
    }
}

/// Context passed into [`View::view`], providing Seedx conveniences alongside raw GPUI access.
pub struct ViewContext<'w, 'c, 'app, V: View> {
    pub window: &'w mut Window,
    pub cx: &'c mut Context<'app, ViewHost<V>>,
}

impl<V: View> ViewContext<'_, '_, '_, V> {
    /// Triggers a re-render of this view.
    pub fn notify(&mut self) {
        self.cx.notify();
    }

    /// Returns the active Seedx theme.
    pub fn theme(&self) -> Theme {
        Theme::current(self.cx)
    }

    /// Updates the global Seedx theme and refreshes windows.
    pub fn set_theme(&mut self, theme: Theme) {
        self.cx.set_global(theme);
        self.cx.refresh_windows();
    }

    /// Mounts a stateful child [`View`] owned by its own GPUI entity.
    pub fn mount<C: View>(
        &mut self,
        build: impl FnOnce(&mut Context<'_, ViewHost<C>>) -> C,
    ) -> Component<C> {
        let entity = self.cx.new(|cx| ViewHost::new(build(cx)));
        Component(entity)
    }

    /// Subscribes this view to a [`Shared<T>`] handle so it re-renders on updates.
    #[cfg(feature = "state")]
    pub fn watch<T: 'static>(&mut self, shared: &Shared<T>) -> Subscription {
        self.cx.observe(shared.entity(), |_, _, cx| cx.notify())
    }

    /// Builds a GPUI click listener that automatically notifies the view after running `handler`.
    pub fn action(
        &self,
        handler: impl Fn(&mut V) + 'static,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        self.cx.listener(move |host, _, _, cx| {
            handler(&mut host.inner);
            cx.notify();
        })
    }

    /// Builds a GPUI event listener with access to the event, window, and context.
    pub fn listener<E: ?Sized>(
        &self,
        handler: impl Fn(&mut V, &E, &mut Window, &mut Context<'_, ViewHost<V>>) + 'static,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        self.cx.listener(move |host, event, window, cx| {
            handler(&mut host.inner, event, window, cx);
            cx.notify();
        })
    }
}
