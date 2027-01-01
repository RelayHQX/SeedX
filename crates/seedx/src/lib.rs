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
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub use gpui::surface;
    pub use gpui::{
        Anchor, Anchored, AnchoredFitMode, Animation, AnimationExt, AnyElement, AssetSource,
        Bounds, Canvas, ClickEvent, ClipboardItem, ContainerQuery, Deferred, Div, Element,
        ElementId, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable,
        FontWeight, Image, ImageCache, ImageCacheElement, ImageCacheError, ImageFormat,
        ImageSource, Img, InputHandler, InteractiveElement, IntoElement, KeyBinding, KeyDownEvent,
        KeyUpEvent, Keystroke, List, ListAlignment, ListOffset, ListState, Modifiers,
        ModifiersChangedEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
        ObjectFit, PaintQuad, ParentElement, PathBuilder, Pixels, Point, Priority, RenderImage,
        Resource, RetainAllImageCache, ScrollEvent, ScrollHandle, SharedString, SharedUri, Size,
        Stateful, StatefulInteractiveElement, Styled, StyledImage, Subscription, Surface,
        SurfaceSource, Svg, Task, TextInputConfiguration, Transformation, UTF16Selection,
        UniformList, UniformListScrollHandle, Window, actions, anchored, canvas, container_query,
        deferred, div, ease_in_out, ease_out_quint, fill, image_cache, img, linear, list, outline,
        px, relative, retain_all, rgb, rgba, size, svg, uniform_list,
    };

    pub use seedx_core::{
        App, Component, Plugin, PluginContext, PluginRegistry, Plugins, SeedxConfig, View,
        ViewContext, ViewHost,
    };
    #[cfg(feature = "state")]
    pub use seedx_core::{Derived, Shared, State, derived, state};
    #[cfg(feature = "router")]
    pub use seedx_core::{PathRouter, Router};
    pub use seedx_theme::{Color, IntoPx, Theme, ThemeColors, ThemeMode};
    #[cfg(feature = "icons")]
    pub use seedx_ui::{AppIcon, Icon, app_icon, icon, icon_path};
    #[cfg(feature = "ui")]
    pub use seedx_ui::{
        Badge, Button, ButtonVariant, Column, Container, Divider, IntoText, Row, ScrollDirection,
        ScrollView, SeedxStyled, Text, badge, button, column, container, divider, pixels, row,
        scroll_view, space, spacer, text,
    };
    #[cfg(feature = "input")]
    pub use seedx_ui::{Input, InputState, input};
}

#[cfg(all(test, feature = "ui"))]
mod tests {
    use super::prelude::*;

    #[test]
    fn seedx_styled_and_gpui_elements_compose_without_ambiguity() {
        let _col = column()
            .fill()
            .fill_width()
            .fill_height()
            .wrap()
            .min_zero()
            .padding(16)
            .gap(12)
            .background(Color::BLACK)
            .rounded(8)
            .border(1, Color::WHITE);

        let _card = column()
            .id("scroll-col")
            .fill()
            .padding(16)
            .spacing(12)
            .background(Color::BLACK)
            .radius(8)
            .bordered(1, Color::WHITE)
            .overflow_y_scroll()
            .child(
                img("assets/banner.png")
                    .width(320)
                    .height(180)
                    .radius(8)
                    .bordered(1, Color::WHITE)
                    .object_fit(ObjectFit::Cover),
            )
            .child(svg().path("assets/logo.svg").width(24).height(24))
            .child(
                div()
                    .id("raw-div")
                    .padding_x(12)
                    .padding_y(8)
                    .margin(4)
                    .margin_x(2)
                    .margin_y(2)
                    .min_width(100)
                    .min_height(40)
                    .max_width(400)
                    .max_height(300)
                    .center(),
            )
            .child(
                canvas(|_, _, _| (), |_, _, _, _| {})
                    .width(100)
                    .height(60)
                    .radius(6),
            )
            .child(
                uniform_list("ulist", 10, |range, _, _| {
                    range.map(|i| text(format!("Item {i}"))).collect()
                })
                .fill()
                .padding(8),
            )
            .child(container_query(|_, _, _| div()).fill().padding(4));

        let _overlay = deferred(anchored().child(row().align_center().gap(8)));

        let handle = ScrollHandle::new();
        let _sv_v = scroll_view("sv-v")
            .vertical()
            .handle(&handle)
            .fill()
            .padding(12)
            .gap(8)
            .background(Color::BLACK)
            .rounded(8)
            .border(1, Color::WHITE);
        let _sv_h = scroll_view("sv-h")
            .horizontal()
            .hide_scrollbars()
            .height(80)
            .gap(8);
        let _sv_b = scroll_view("sv-b")
            .both()
            .propagate_scroll()
            .restrict_to_axis()
            .width(300)
            .height(200);
        assert_eq!(_sv_v.scroll_direction(), ScrollDirection::Vertical);
        assert_eq!(_sv_h.scroll_direction(), ScrollDirection::Horizontal);
        assert_eq!(_sv_b.scroll_direction(), ScrollDirection::Both);
    }
}
