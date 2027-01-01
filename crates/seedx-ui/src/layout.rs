use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, DefiniteLength, Div, Element, ElementId,
    GlobalElementId, InspectorElementId, InteractiveElement, Interactivity, LayoutId,
    ParentElement, Pixels, StyleRefinement, Styled, Window, div, px,
};
use seedx_theme::{Color, IntoPx};

/// Seedx ergonomic styling helpers implemented for **all** GPUI [`Styled`] elements
/// (`div()`, `img()`, `svg()`, `canvas()`, `list()`, `uniform_list()`, `surface()`,
/// `Column`, `Row`, `Container`, `Input`, and `Stateful<E>`).
pub trait SeedxStyled: Styled + Sized {
    /// Sets the gap between children in pixels (for `Column`/`Row`/`Container`, `.gap(12)` also works).
    fn spacing(mut self, gap: impl IntoPx) -> Self {
        let g: DefiniteLength = gap.into_px().into();
        let s = &mut self.style().gap;
        s.width = Some(g);
        s.height = Some(g);
        self
    }

    /// Sets uniform padding on all sides in pixels.
    fn padding(self, padding: impl IntoPx) -> Self {
        self.p(padding.into_px())
    }

    /// Sets horizontal padding in pixels.
    fn padding_x(self, padding: impl IntoPx) -> Self {
        self.px(padding.into_px())
    }

    /// Sets vertical padding in pixels.
    fn padding_y(self, padding: impl IntoPx) -> Self {
        self.py(padding.into_px())
    }

    /// Sets uniform margin on all sides in pixels.
    fn margin(self, margin: impl IntoPx) -> Self {
        self.m(margin.into_px())
    }

    /// Sets horizontal margin in pixels.
    fn margin_x(self, margin: impl IntoPx) -> Self {
        self.mx(margin.into_px())
    }

    /// Sets vertical margin in pixels.
    fn margin_y(self, margin: impl IntoPx) -> Self {
        self.my(margin.into_px())
    }

    /// Expands to fill all available space (`size_full`).
    fn fill(self) -> Self {
        self.size_full()
    }

    /// Expands width to 100% (`w_full`).
    fn fill_width(self) -> Self {
        self.w_full()
    }

    /// Expands height to 100% (`h_full`).
    fn fill_height(self) -> Self {
        self.h_full()
    }

    /// Wraps flex children onto multiple lines when space runs out (`flex_wrap`).
    fn wrap(self) -> Self {
        self.flex_wrap()
    }

    /// Resets minimum width and height to `0` so flex/scroll children can shrink cleanly.
    fn min_zero(self) -> Self {
        self.min_w_0().min_h_0()
    }

    /// Sets explicit width in pixels.
    fn width(self, width: impl IntoPx) -> Self {
        self.w(width.into_px())
    }

    /// Sets explicit height in pixels.
    fn height(self, height: impl IntoPx) -> Self {
        self.h(height.into_px())
    }

    /// Sets minimum width in pixels.
    fn min_width(self, width: impl IntoPx) -> Self {
        self.min_w(width.into_px())
    }

    /// Sets minimum height in pixels.
    fn min_height(self, height: impl IntoPx) -> Self {
        self.min_h(height.into_px())
    }

    /// Sets maximum width in pixels.
    fn max_width(self, width: impl IntoPx) -> Self {
        self.max_w(width.into_px())
    }

    /// Sets maximum height in pixels.
    fn max_height(self, height: impl IntoPx) -> Self {
        self.max_h(height.into_px())
    }

    /// Centers children on both axes.
    fn center(self) -> Self {
        self.items_center().justify_center()
    }

    /// Centers children along the cross axis.
    fn align_center(self) -> Self {
        self.items_center()
    }

    /// Sets the background color.
    fn background(self, color: impl Into<Color>) -> Self {
        self.bg(color.into().to_gpui())
    }

    /// Sets uniform corner radius in pixels (for `Column`/`Row`/`Container`, `.rounded(8)` also works).
    fn radius(mut self, radius: impl IntoPx) -> Self {
        let r: AbsoluteLength = radius.into_px().into();
        let c = &mut self.style().corner_radii;
        c.top_left = Some(r);
        c.top_right = Some(r);
        c.bottom_right = Some(r);
        c.bottom_left = Some(r);
        self
    }

    /// Sets a uniform border width and color (for `Column`/`Row`/`Container`, `.border(1, c)` also works).
    fn bordered(mut self, width: impl IntoPx, color: impl Into<Color>) -> Self {
        let w: AbsoluteLength = width.into_px().into();
        let b = &mut self.style().border_widths;
        b.top = Some(w);
        b.right = Some(w);
        b.bottom = Some(w);
        b.left = Some(w);
        self.border_color(color.into().to_gpui())
    }
}

impl<T: Styled> SeedxStyled for T {}

macro_rules! impl_layout_box {
    ($name:ident) => {
        impl $name {
            /// Sets the gap between children in pixels.
            pub fn gap(self, gap: impl IntoPx) -> Self {
                SeedxStyled::spacing(self, gap)
            }

            /// Sets uniform padding on all sides in pixels.
            pub fn padding(self, padding: impl IntoPx) -> Self {
                SeedxStyled::padding(self, padding)
            }

            /// Sets horizontal padding in pixels.
            pub fn padding_x(self, padding: impl IntoPx) -> Self {
                SeedxStyled::padding_x(self, padding)
            }

            /// Sets vertical padding in pixels.
            pub fn padding_y(self, padding: impl IntoPx) -> Self {
                SeedxStyled::padding_y(self, padding)
            }

            /// Expands to fill all available space (`size_full`).
            pub fn fill(self) -> Self {
                SeedxStyled::fill(self)
            }

            /// Expands width to 100% (`w_full`).
            pub fn fill_width(self) -> Self {
                SeedxStyled::fill_width(self)
            }

            /// Expands height to 100% (`h_full`).
            pub fn fill_height(self) -> Self {
                SeedxStyled::fill_height(self)
            }

            /// Wraps flex children onto multiple lines (`flex_wrap`).
            pub fn wrap(self) -> Self {
                SeedxStyled::wrap(self)
            }

            /// Resets minimum width and height to `0` for flex/scroll shrinking.
            pub fn min_zero(self) -> Self {
                SeedxStyled::min_zero(self)
            }

            /// Sets explicit width in pixels.
            pub fn width(self, width: impl IntoPx) -> Self {
                SeedxStyled::width(self, width)
            }

            /// Sets explicit height in pixels.
            pub fn height(self, height: impl IntoPx) -> Self {
                SeedxStyled::height(self, height)
            }

            /// Centers children on both axes.
            pub fn center(self) -> Self {
                SeedxStyled::center(self)
            }

            /// Centers children along the cross axis.
            pub fn align_center(self) -> Self {
                SeedxStyled::align_center(self)
            }

            /// Distributes children with space between along the main axis.
            pub fn justify_between(mut self) -> Self {
                self.0 = self.0.justify_between();
                self
            }

            /// Sets the background color.
            pub fn background(self, color: impl Into<Color>) -> Self {
                SeedxStyled::background(self, color)
            }

            /// Sets uniform corner radius in pixels.
            pub fn rounded(self, radius: impl IntoPx) -> Self {
                SeedxStyled::radius(self, radius)
            }

            /// Sets a uniform border width and color.
            pub fn border(self, width: impl IntoPx, color: impl Into<Color>) -> Self {
                SeedxStyled::bordered(self, width, color)
            }

            /// Escape hatch for applying arbitrary raw GPUI `Div` styling/interactions.
            pub fn raw(mut self, f: impl FnOnce(Div) -> Div) -> Self {
                self.0 = f(self.0);
                self
            }

            /// Unwraps into the underlying GPUI `Div`.
            pub fn into_div(self) -> Div {
                self.0
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.0.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                self.0.style()
            }
        }

        impl InteractiveElement for $name {
            fn interactivity(&mut self) -> &mut Interactivity {
                self.0.interactivity()
            }
        }

        impl Element for $name {
            type RequestLayoutState = <Div as Element>::RequestLayoutState;
            type PrepaintState = <Div as Element>::PrepaintState;

            fn id(&self) -> Option<ElementId> {
                Element::id(&self.0)
            }

            fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
                self.0.source_location()
            }

            fn request_layout(
                &mut self,
                id: Option<&GlobalElementId>,
                inspector_id: Option<&InspectorElementId>,
                window: &mut Window,
                cx: &mut App,
            ) -> (LayoutId, Self::RequestLayoutState) {
                self.0.request_layout(id, inspector_id, window, cx)
            }

            fn prepaint(
                &mut self,
                id: Option<&GlobalElementId>,
                inspector_id: Option<&InspectorElementId>,
                bounds: Bounds<Pixels>,
                request_layout: &mut Self::RequestLayoutState,
                window: &mut Window,
                cx: &mut App,
            ) -> Self::PrepaintState {
                self.0
                    .prepaint(id, inspector_id, bounds, request_layout, window, cx)
            }

            fn paint(
                &mut self,
                id: Option<&GlobalElementId>,
                inspector_id: Option<&InspectorElementId>,
                bounds: Bounds<Pixels>,
                request_layout: &mut Self::RequestLayoutState,
                prepaint: &mut Self::PrepaintState,
                window: &mut Window,
                cx: &mut App,
            ) {
                self.0.paint(
                    id,
                    inspector_id,
                    bounds,
                    request_layout,
                    prepaint,
                    window,
                    cx,
                )
            }
        }
    };
}

/// Vertical flex container (`div().flex().flex_col()`).
pub struct Column(Div);

/// Horizontal flex container (`div().flex().flex_row()`).
pub struct Row(Div);

/// Generic styled box container (`div()`).
pub struct Container(Div);

impl_layout_box!(Column);
impl_layout_box!(Row);
impl_layout_box!(Container);

/// Creates a vertical flex column.
pub fn column() -> Column {
    Column(div().flex().flex_col())
}

/// Creates a horizontal flex row.
pub fn row() -> Row {
    Row(div().flex().flex_row())
}

/// Creates a general-purpose container box.
pub fn container() -> Container {
    Container(div())
}

/// Flexible spacer that grows to fill remaining space in a `row()` or `column()`.
pub fn spacer() -> Div {
    div().flex_1()
}

/// Convenience helper for fixed width/height empty spacing.
pub fn space(size: impl IntoPx) -> Div {
    let s = size.into_px();
    div().w(s).h(s)
}

/// Helper to create a `px` value directly.
pub fn pixels(value: impl IntoPx) -> Pixels {
    value.into_px()
}

pub fn thin_border_width() -> Pixels {
    px(1.0)
}
