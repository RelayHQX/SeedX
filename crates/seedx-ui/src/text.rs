use gpui::{
    App, Div, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
};
#[cfg(feature = "state")]
use seedx_core::State;
use seedx_theme::{Color, IntoPx, Theme};
#[cfg(feature = "state")]
use std::fmt::Display;

/// Conversion trait allowing `text(...)` to accept `&str`, `String`, numbers, `State<T>`, etc.
pub trait IntoText {
    fn into_text(self) -> SharedString;
}

impl IntoText for &'static str {
    fn into_text(self) -> SharedString {
        SharedString::new_static(self)
    }
}

impl IntoText for String {
    fn into_text(self) -> SharedString {
        SharedString::from(self)
    }
}

impl IntoText for SharedString {
    fn into_text(self) -> SharedString {
        self
    }
}

macro_rules! impl_display_into_text {
    ($($ty:ty),* $(,)?) => {
        $(
            impl IntoText for $ty {
                fn into_text(self) -> SharedString {
                    SharedString::from(self.to_string())
                }
            }
        )*
    };
}

impl_display_into_text!(
    u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32, f64, bool
);

#[cfg(feature = "state")]
impl<T: Display + Clone + 'static> IntoText for State<T> {
    fn into_text(self) -> SharedString {
        SharedString::from(self.get().to_string())
    }
}

#[cfg(feature = "state")]
impl<T: Display + Clone + 'static> IntoText for &State<T> {
    fn into_text(self) -> SharedString {
        SharedString::from(self.get().to_string())
    }
}

/// Ergonomic text element with theme-aware defaults.
#[derive(IntoElement)]
pub struct Text {
    content: SharedString,
    size: Option<gpui::Pixels>,
    color: Option<Color>,
    muted: bool,
    weight: Option<FontWeight>,
}

/// Creates a [`Text`] element from strings, numbers, or `State<T>`.
pub fn text(content: impl IntoText) -> Text {
    Text {
        content: content.into_text(),
        size: None,
        color: None,
        muted: false,
        weight: None,
    }
}

impl Text {
    pub fn size(mut self, size: impl IntoPx) -> Self {
        self.size = Some(size.into_px());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn muted(mut self) -> Self {
        self.muted = true;
        self
    }

    pub fn bold(mut self) -> Self {
        self.weight = Some(FontWeight::BOLD);
        self
    }

    pub fn semibold(mut self) -> Self {
        self.weight = Some(FontWeight::SEMIBOLD);
        self
    }

    pub fn medium(mut self) -> Self {
        self.weight = Some(FontWeight::MEDIUM);
        self
    }
}

impl RenderOnce for Text {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let color = self.color.unwrap_or(if self.muted {
            theme.colors.text_muted
        } else {
            theme.colors.text
        });

        let mut el: Div = div().text_color(color.to_gpui());
        if let Some(size) = self.size {
            el = el.text_size(size);
        } else {
            el = el.text_sm();
        }
        if let Some(weight) = self.weight {
            el = el.font_weight(weight);
        }
        el.child(self.content)
    }
}
