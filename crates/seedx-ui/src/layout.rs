use gpui::{
    AbsoluteLength, AnyElement, DefiniteLength, Div, IntoElement, ParentElement, StyleRefinement,
    Styled, div, px,
};
use seedx_theme::{Color, IntoPx};

macro_rules! impl_layout_box {
    ($name:ident) => {
        impl $name {
            /// Sets the gap between children in pixels.
            pub fn gap(mut self, gap: impl IntoPx) -> Self {
                let g: DefiniteLength = gap.into_px().into();
                let s = &mut self.0.style().gap;
                s.width = Some(g);
                s.height = Some(g);
                self
            }

            /// Sets uniform padding on all sides in pixels.
            pub fn padding(mut self, padding: impl IntoPx) -> Self {
                let p = padding.into_px();
                self.0 = self.0.p(p);
                self
            }

            /// Sets horizontal padding in pixels.
            pub fn padding_x(mut self, padding: impl IntoPx) -> Self {
                let p = padding.into_px();
                self.0 = self.0.px(p);
                self
            }

            /// Sets vertical padding in pixels.
            pub fn padding_y(mut self, padding: impl IntoPx) -> Self {
                let p = padding.into_px();
                self.0 = self.0.py(p);
                self
            }

            /// Expands to fill all available space (`size_full`).
            pub fn fill(mut self) -> Self {
                self.0 = self.0.size_full();
                self
            }

            /// Sets explicit width in pixels.
            pub fn width(mut self, width: impl IntoPx) -> Self {
                self.0 = self.0.w(width.into_px());
                self
            }

            /// Sets explicit height in pixels.
            pub fn height(mut self, height: impl IntoPx) -> Self {
                self.0 = self.0.h(height.into_px());
                self
            }

            /// Centers children on both axes.
            pub fn center(mut self) -> Self {
                self.0 = self.0.items_center().justify_center();
                self
            }

            /// Centers children along the cross axis.
            pub fn align_center(mut self) -> Self {
                self.0 = self.0.items_center();
                self
            }

            /// Distributes children with space between along the main axis.
            pub fn justify_between(mut self) -> Self {
                self.0 = self.0.justify_between();
                self
            }

            /// Sets the background color.
            pub fn background(mut self, color: impl Into<Color>) -> Self {
                self.0 = self.0.bg(color.into().to_gpui());
                self
            }

            /// Sets uniform corner radius in pixels.
            pub fn rounded(mut self, radius: impl IntoPx) -> Self {
                let r: AbsoluteLength = radius.into_px().into();
                let c = &mut self.0.style().corner_radii;
                c.top_left = Some(r);
                c.top_right = Some(r);
                c.bottom_right = Some(r);
                c.bottom_left = Some(r);
                self
            }

            /// Sets a uniform border width and color.
            pub fn border(mut self, width: impl IntoPx, color: impl Into<Color>) -> Self {
                let w: AbsoluteLength = width.into_px().into();
                let b = &mut self.0.style().border_widths;
                b.top = Some(w);
                b.right = Some(w);
                b.bottom = Some(w);
                b.left = Some(w);
                self.0 = self.0.border_color(color.into().to_gpui());
                self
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

        impl IntoElement for $name {
            type Element = Div;

            fn into_element(self) -> Self::Element {
                self.0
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
pub fn pixels(value: impl IntoPx) -> gpui::Pixels {
    value.into_px()
}

pub fn thin_border_width() -> gpui::Pixels {
    px(1.0)
}
