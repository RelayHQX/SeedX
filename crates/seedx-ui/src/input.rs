use gpui::prelude::FluentBuilder;
use gpui::{
    App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Refineable, RenderOnce, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Window, div, px,
};
use seedx_core::{State, View, ViewContext};
use seedx_theme::Theme;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

/// Reactive state handle for [`Input`] storing the text value and GPUI [`FocusHandle`].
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

    /// Exposes the underlying reactive [`State<String>`].
    pub fn state(&self) -> &State<String> {
        &self.value
    }

    /// Returns (creating if needed) the underlying GPUI [`FocusHandle`].
    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.ensure_focus_handle(cx)
    }

    /// Returns `true` if this input currently holds keyboard focus in `window`.
    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus
            .lock()
            .expect("focus mutex poisoned")
            .as_ref()
            .is_some_and(|handle| handle.is_focused(window))
    }

    /// Focuses this input in `window`.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        let handle = self.ensure_focus_handle(cx);
        handle.focus(window, cx);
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
type TextCallback = Rc<dyn Fn(&str, &mut App) + 'static>;

/// Interactive single-line text input bound to [`InputState`].
///
/// Implements GPUI's [`Styled`] (and [`SeedxStyled`](crate::SeedxStyled)) so sizing,
/// padding, borders, backgrounds, and margins can be customized directly.
#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    state: InputState,
    focus: FocusHandle,
    placeholder: SharedString,
    masked: bool,
    style: StyleRefinement,
    on_change: Option<TextCallback>,
    on_submit: Option<TextCallback>,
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
        masked: false,
        style: StyleRefinement::default(),
        on_change: None,
        on_submit: None,
        on_key_down: Box::new(on_key_down),
    }
}

impl Input {
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Masks characters (for passwords/secrets).
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Runs whenever the text value changes due to key input.
    pub fn on_change(mut self, f: impl Fn(&str, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Runs when `Enter` is pressed while this input is focused.
    pub fn on_submit(mut self, f: impl Fn(&str, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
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
        let state_for_callbacks = self.state.clone();
        let on_change = self.on_change.clone();
        let on_submit = self.on_submit.clone();
        let on_key_down = self.on_key_down;

        let display_text = if self.masked {
            "•".repeat(value.chars().count())
        } else {
            value
        };

        let mut el = div()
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
                cx.stop_propagation();
            })
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "enter" {
                    if let Some(submit) = &on_submit {
                        let current = state_for_callbacks.get();
                        submit(&current, cx);
                    }
                    return;
                }
                let before = state_for_callbacks.get();
                on_key_down(event, window, cx);
                if let Some(change) = &on_change {
                    let after = state_for_callbacks.get();
                    if after != before {
                        change(&after, cx);
                    }
                }
            })
            .when(is_empty, |el| el.child(self.placeholder))
            .when(!is_empty, |el| {
                el.child(if focused {
                    format!("{display_text}|")
                } else {
                    display_text
                })
            });

        el.style().refine(&self.style);
        el
    }
}
