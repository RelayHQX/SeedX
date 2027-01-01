use gpui::prelude::FluentBuilder;
use gpui::{
    App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use seedx_core::{State, View, ViewContext};
use seedx_theme::Theme;
use std::sync::{Arc, Mutex};

/// Reactive state handle for [`Input`] storing the text value and focus handle.
#[derive(Clone, Default)]
pub struct InputState {
    value: State<String>,
    focus: Arc<Mutex<Option<FocusHandle>>>,
}

impl InputState {
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            value: State::new(initial.into()),
            focus: Arc::new(Mutex::new(None)),
        }
    }

    pub fn get(&self) -> String {
        self.value.get()
    }

    pub fn set(&self, value: impl Into<String>) {
        self.value.set(value.into());
    }

    pub fn clear(&self) {
        self.value.set(String::new());
    }

    fn ensure_focus_handle(&self, cx: &App) -> FocusHandle {
        let mut guard = self.focus.lock().expect("focus mutex poisoned");
        if let Some(handle) = guard.as_ref() {
            return handle.clone();
        }
        let handle = cx.focus_handle();
        *guard = Some(handle.clone());
        handle
    }
}

type KeyDownHandler = Box<dyn Fn(&KeyDownEvent, &mut Window, &mut App) + 'static>;

/// Interactive single-line text input bound to [`InputState`].
#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    state: InputState,
    focus: FocusHandle,
    placeholder: SharedString,
    on_key_down: KeyDownHandler,
}

/// Creates a text [`Input`] bound to `state`.
pub fn input<V: View>(id: impl Into<ElementId>, state: &InputState, cx: &ViewContext<V>) -> Input {
    let focus = state.ensure_focus_handle(cx.cx);
    let state_clone = state.clone();
    let on_key_down = cx.listener(move |_this, event: &KeyDownEvent, _window, cx| {
        let ks = &event.keystroke;
        if ks.modifiers.control || ks.modifiers.platform || ks.modifiers.alt {
            return;
        }
        if ks.key == "backspace" {
            state_clone.value.update(|s| {
                s.pop();
            });
            cx.notify();
            return;
        }
        if let Some(ch) = ks.key_char.as_deref()
            && !ch.chars().any(char::is_control)
        {
            state_clone.value.update(|s| s.push_str(ch));
            cx.notify();
        } else if ks.key.len() == 1 {
            state_clone.value.update(|s| s.push_str(&ks.key));
            cx.notify();
        } else if ks.key == "space" {
            state_clone.value.update(|s| s.push(' '));
            cx.notify();
        }
    });

    Input {
        id: id.into(),
        state: state.clone(),
        focus,
        placeholder: SharedString::new_static(""),
        on_key_down: Box::new(on_key_down),
    }
}

impl Input {
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = theme.colors;
        let focused = self.focus.is_focused(window);
        let value = self.state.get();
        let is_empty = value.is_empty();
        let focus_on_click = self.focus.clone();

        div()
            .id(self.id)
            .track_focus(&self.focus)
            .w_full()
            .min_h(px(38.0))
            .px_3()
            .py_2()
            .rounded_md()
            .bg(c.surface.to_gpui())
            .border_1()
            .border_color(if focused {
                c.primary.to_gpui()
            } else {
                c.border.to_gpui()
            })
            .text_sm()
            .text_color(if is_empty {
                c.text_muted.to_gpui()
            } else {
                c.text.to_gpui()
            })
            .cursor_text()
            .on_click(move |_, window, cx| {
                focus_on_click.focus(window, cx);
            })
            .on_key_down(move |event, window, cx| (self.on_key_down)(event, window, cx))
            .when(is_empty, |el| el.child(self.placeholder))
            .when(!is_empty, |el| {
                el.child(if focused { format!("{value}|") } else { value })
            })
    }
}
