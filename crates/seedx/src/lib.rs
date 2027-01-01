//! **Seedx** — A lightweight, ergonomic Rust desktop framework powered by GPUI.
//!
//! > Seedx makes GPUI applications easier to structure, write and maintain
//! > without hiding GPUI or Rust from developers.

pub use gpui;
pub use gpui_platform;
pub use seedx_core as core;
pub use seedx_theme as theme;
#[cfg(feature = "ui")]
pub use seedx_ui as ui;

#[cfg(feature = "macros")]
pub use seedx_macros as macros;

/// Implements `gpui::IntoElement` for any `RenderOnce` component without
/// requiring a direct `gpui` dependency in your `Cargo.toml`.
#[macro_export]
macro_rules! into_element {
    ($($ty:ty),* $(,)?) => {
        $(
            impl $crate::gpui::IntoElement for $ty {
                type Element = $crate::gpui::ViewElement<Self>;

                #[track_caller]
                fn into_element(self) -> Self::Element {
                    $crate::gpui::ViewElement::new(self)
                }

                #[track_caller]
                #[inline(never)]
                fn into_any_element(self) -> $crate::gpui::AnyElement {
                    $crate::gpui::Element::into_any(self.into_element())
                }
            }
        )*
    };
}

/// Convenient imports for Seedx applications.
///
/// Includes Seedx's enabled core traits, layout primitives, components, theme types,
/// and GPUI's essential element/styling traits. Raw GPUI remains accessible
/// under `seedx::gpui`.
#[allow(unused_imports)]
pub mod prelude {
    pub use crate::gpui;
    pub use gpui::prelude::*;
    pub use gpui::{
        AnyElement, ClickEvent, Div, ElementId, Entity, FontWeight, IntoElement, ParentElement,
        SharedString, Styled, Subscription, Window, div, px, rgb, rgba,
    };

    pub use seedx_core::{App, Component, SeedxConfig, View, ViewContext, ViewHost};
    #[cfg(feature = "state")]
    pub use seedx_core::{Derived, Shared, State, derived, state};
    #[cfg(feature = "router")]
    pub use seedx_core::{PathRouter, Router};
    pub use seedx_theme::{Color, IntoPx, Theme, ThemeColors, ThemeMode};
    #[cfg(feature = "icons")]
    pub use seedx_ui::{AppIcon, Icon, app_icon, icon, icon_path};
    #[cfg(feature = "ui")]
    pub use seedx_ui::{
        Badge, Button, ButtonVariant, Card, Column, Container, Divider, IntoText, Row, Text, badge,
        button, card, column, container, divider, pixels, row, space, spacer, text,
    };
    #[cfg(feature = "input")]
    pub use seedx_ui::{Input, InputState, input};
}
