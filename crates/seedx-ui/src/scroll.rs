use crate::layout::SeedxStyled;
use gpui::{
    AlignItems, AnyElement, App, Bounds, CursorStyle, DispatchPhase, Div, Element, ElementId,
    FlexDirection, Global, GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId,
    InteractiveElement, Interactivity, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Overflow, ParentElement, Pixels, Point, ScrollHandle, Stateful,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, WindowId, div, fill, point, px,
    rgba, size,
};
use seedx_theme::{Color, IntoPx, Theme, ThemeMode};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const SCROLLBAR_GUTTER_PX: f32 = 10.0;
const SCROLLBAR_THUMB_THICKNESS_PX: f32 = 6.0;
const SCROLLBAR_MARGIN_PX: f32 = 2.0;
const SCROLLBAR_MIN_THUMB_PX: f32 = 24.0;

/// Scroll axis direction for [`ScrollView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollDirection {
    /// Scrolls vertically (`overflow_y_scroll`, flex column layout).
    #[default]
    Vertical,
    /// Scrolls horizontally (`overflow_x_scroll`, flex row layout).
    Horizontal,
    /// Scrolls on both X and Y axes (`overflow_scroll`).
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DragAxis {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug)]
struct ActiveDrag {
    axis: DragAxis,
    start_mouse: Point<Pixels>,
    start_offset: Point<Pixels>,
}

#[derive(Default)]
struct ScrollViewInternalState {
    handle: ScrollHandle,
    drag: Option<ActiveDrag>,
}

type SharedScrollState = Rc<RefCell<ScrollViewInternalState>>;

#[derive(Default)]
struct ScrollViewRegistry {
    entries: HashMap<(WindowId, GlobalElementId), SharedScrollState>,
}

impl Global for ScrollViewRegistry {}

/// Ergonomic scrollable container built directly on GPUI's `Stateful<Div>`.
///
/// Seedx defaults enabled out of the box:
/// - **Non-shrinking inner content**: children never get compressed below their natural size.
/// - **Visible interactive scrollbars**: active track & draggable thumb when content overflows
///   (opt out with `.hide_scrollbars()`).
/// - **Nested scroll isolation**: cursor/touchpad scrolling inside a scrollable `ScrollView`
///   stops propagation so parent pages do not scroll simultaneously (opt out with `.propagate_scroll()`).
pub struct ScrollView {
    outer: Option<Stateful<Div>>,
    content: Option<Div>,
    direction: ScrollDirection,
    user_handle: Option<ScrollHandle>,
    show_scrollbars: bool,
    isolate_scroll: bool,
}

fn configure_content(content: Div, direction: ScrollDirection) -> Div {
    match direction {
        ScrollDirection::Vertical => content
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .flex_shrink_0(),
        ScrollDirection::Horizontal => content
            .h_full()
            .min_h_0()
            .flex()
            .flex_row()
            .flex_shrink_0(),
        ScrollDirection::Both => content.flex().flex_col().items_start().flex_shrink_0(),
    }
}

/// Creates a scrollable [`ScrollView`] (defaults to [`ScrollDirection::Vertical`],
/// active scrollbars enabled, and nested scroll isolation enabled).
pub fn scroll_view(id: impl Into<ElementId>) -> ScrollView {
    let outer = div()
        .id(id)
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .scrollbar_width(px(SCROLLBAR_GUTTER_PX));
    let content = configure_content(div(), ScrollDirection::Vertical);
    ScrollView {
        outer: Some(outer),
        content: Some(content),
        direction: ScrollDirection::Vertical,
        user_handle: None,
        show_scrollbars: true,
        isolate_scroll: true,
    }
}

impl ScrollView {
    fn outer_mut(&mut self) -> &mut Stateful<Div> {
        self.outer.as_mut().expect("ScrollView outer missing")
    }

    fn map_outer(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div>) -> Self {
        let outer = self.outer.take().expect("ScrollView outer missing");
        self.outer = Some(f(outer));
        self
    }

    /// Sets the scroll axis direction and updates the inner content layout.
    pub fn direction(mut self, direction: ScrollDirection) -> Self {
        self.direction = direction;
        let style = &mut self.outer_mut().interactivity().base_style;
        match direction {
            ScrollDirection::Vertical => {
                style.overflow.x = None;
                style.overflow.y = Some(Overflow::Scroll);
                style.flex_direction = Some(FlexDirection::Column);
                style.align_items = None;
                style.allow_concurrent_scroll = None;
            }
            ScrollDirection::Horizontal => {
                style.overflow.x = Some(Overflow::Scroll);
                style.overflow.y = None;
                style.flex_direction = Some(FlexDirection::Row);
                style.align_items = Some(AlignItems::FlexStart);
                style.allow_concurrent_scroll = None;
            }
            ScrollDirection::Both => {
                style.overflow.x = Some(Overflow::Scroll);
                style.overflow.y = Some(Overflow::Scroll);
                style.flex_direction = Some(FlexDirection::Column);
                style.align_items = Some(AlignItems::FlexStart);
                style.allow_concurrent_scroll = Some(true);
            }
        }
        if let Some(mut content) = self.content.take() {
            content.style().size.width = None;
            content.style().size.height = None;
            content.style().min_size.width = None;
            content.style().min_size.height = None;
            content.style().align_items = None;
            self.content = Some(configure_content(content, direction));
        }
        self
    }

    /// Configures vertical scrolling (flex column + `overflow_y_scroll`).
    pub fn vertical(self) -> Self {
        self.direction(ScrollDirection::Vertical)
    }

    /// Configures horizontal scrolling (flex row + `overflow_x_scroll`).
    pub fn horizontal(self) -> Self {
        self.direction(ScrollDirection::Horizontal)
    }

    /// Configures 2D scrolling on both axes (`overflow_scroll` with concurrent scroll enabled).
    pub fn both(self) -> Self {
        self.direction(ScrollDirection::Both)
    }

    /// Returns the configured [`ScrollDirection`].
    pub fn scroll_direction(&self) -> ScrollDirection {
        self.direction
    }

    /// Binds an external GPUI [`ScrollHandle`] to inspect or control scroll offset.
    pub fn handle(mut self, scroll_handle: &ScrollHandle) -> Self {
        self.user_handle = Some(scroll_handle.clone());
        self.map_outer(|o| o.track_scroll(scroll_handle))
    }

    /// Hides the built-in visible scrollbar track/thumb and removes the reserved gutter.
    pub fn hide_scrollbars(mut self) -> Self {
        self.show_scrollbars = false;
        self.map_outer(|o| o.scrollbar_width(px(0.0)))
    }

    /// Allows scroll wheel/touchpad events to bubble up to parent scroll views.
    pub fn propagate_scroll(mut self) -> Self {
        self.isolate_scroll = false;
        self
    }

    /// Restricts scrolling to the dominant axis of the input gesture.
    pub fn restrict_to_axis(self) -> Self {
        self.map_outer(|o| o.restrict_scroll_to_axis())
    }

    /// Sets the gap between scrollable children in pixels.
    pub fn gap(mut self, gap: impl IntoPx) -> Self {
        if let Some(content) = self.content.take() {
            self.content = Some(SeedxStyled::spacing(content, gap));
        }
        self
    }

    /// Sets uniform padding inside the scrollable content area in pixels.
    pub fn padding(mut self, padding: impl IntoPx) -> Self {
        if let Some(content) = self.content.take() {
            self.content = Some(SeedxStyled::padding(content, padding));
        }
        self
    }

    /// Sets horizontal padding inside the scrollable content area in pixels.
    pub fn padding_x(mut self, padding: impl IntoPx) -> Self {
        if let Some(content) = self.content.take() {
            self.content = Some(SeedxStyled::padding_x(content, padding));
        }
        self
    }

    /// Sets vertical padding inside the scrollable content area in pixels.
    pub fn padding_y(mut self, padding: impl IntoPx) -> Self {
        if let Some(content) = self.content.take() {
            self.content = Some(SeedxStyled::padding_y(content, padding));
        }
        self
    }

    /// Expands the scroll viewport to fill all available space (`size_full`).
    pub fn fill(self) -> Self {
        SeedxStyled::fill(self)
    }

    /// Expands the scroll viewport width to 100% (`w_full`).
    pub fn fill_width(self) -> Self {
        SeedxStyled::fill_width(self)
    }

    /// Expands the scroll viewport height to 100% (`h_full`).
    pub fn fill_height(self) -> Self {
        SeedxStyled::fill_height(self)
    }

    /// Sets explicit viewport width in pixels.
    pub fn width(self, width: impl IntoPx) -> Self {
        SeedxStyled::width(self, width)
    }

    /// Sets explicit viewport height in pixels.
    pub fn height(self, height: impl IntoPx) -> Self {
        SeedxStyled::height(self, height)
    }

    /// Sets the scroll viewport background color.
    pub fn background(self, color: impl Into<Color>) -> Self {
        SeedxStyled::background(self, color)
    }

    /// Sets uniform corner radius on the scroll viewport in pixels.
    pub fn rounded(self, radius: impl IntoPx) -> Self {
        SeedxStyled::radius(self, radius)
    }

    /// Sets a uniform border width and color on the scroll viewport.
    pub fn border(self, width: impl IntoPx, color: impl Into<Color>) -> Self {
        SeedxStyled::bordered(self, width, color)
    }

    /// Escape hatch for applying arbitrary GPUI `Stateful<Div>` methods to the viewport.
    pub fn raw(self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div>) -> Self {
        self.map_outer(f)
    }

    /// Unwraps into the underlying GPUI `Stateful<Div>` with its content mounted.
    pub fn into_div(mut self) -> Stateful<Div> {
        let mut outer = self.outer.take().expect("ScrollView outer missing");
        if let Some(content) = self.content.take() {
            outer = outer.child(content);
        }
        outer
    }

    fn allows_vertical(&self) -> bool {
        matches!(
            self.direction,
            ScrollDirection::Vertical | ScrollDirection::Both
        )
    }

    fn allows_horizontal(&self) -> bool {
        matches!(
            self.direction,
            ScrollDirection::Horizontal | ScrollDirection::Both
        )
    }
}

impl ParentElement for ScrollView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        if let Some(content) = &mut self.content {
            content.extend(elements);
        } else {
            self.outer_mut().extend(elements);
        }
    }
}

impl Styled for ScrollView {
    fn style(&mut self) -> &mut StyleRefinement {
        self.outer_mut().style()
    }
}

impl InteractiveElement for ScrollView {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.outer_mut().interactivity()
    }
}

impl StatefulInteractiveElement for ScrollView {}

pub struct ScrollViewLayoutState {
    outer: <Stateful<Div> as Element>::RequestLayoutState,
    state: SharedScrollState,
    handle: ScrollHandle,
}

pub struct ScrollViewPrepaint {
    outer: <Stateful<Div> as Element>::PrepaintState,
    v_hitbox: Option<Hitbox>,
    h_hitbox: Option<Hitbox>,
}

#[derive(Clone, Copy)]
struct ScrollbarMetrics {
    track: Bounds<Pixels>,
    thumb: Bounds<Pixels>,
    track_span: Pixels,
    thumb_span: Pixels,
    max_scroll: Pixels,
}

fn vertical_metrics(
    bounds: Bounds<Pixels>,
    offset: Point<Pixels>,
    max_offset: Point<Pixels>,
    has_horizontal: bool,
) -> Option<ScrollbarMetrics> {
    if max_offset.y <= px(0.5) {
        return None;
    }
    let margin = px(SCROLLBAR_MARGIN_PX);
    let gutter = px(SCROLLBAR_GUTTER_PX);
    let thumb_w = px(SCROLLBAR_THUMB_THICKNESS_PX);
    let corner_reserve = if has_horizontal { gutter } else { px(0.0) };
    let track_h = (bounds.size.height - margin * 2.0 - corner_reserve).max(px(0.0));
    if track_h <= px(4.0) {
        return None;
    }

    let track_x = bounds.right() - gutter;
    let track = Bounds::new(
        point(track_x, bounds.origin.y + margin),
        size(gutter, track_h),
    );

    let total_h = bounds.size.height + max_offset.y;
    let thumb_h = (track_h * (bounds.size.height / total_h))
        .max(px(SCROLLBAR_MIN_THUMB_PX))
        .min(track_h);
    let travel = (track_h - thumb_h).max(px(0.0));
    let ratio = if max_offset.y > px(0.0) {
        (-offset.y / max_offset.y).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_y = track.origin.y + travel * ratio;
    let thumb_x = bounds.right() - margin - thumb_w;
    let thumb = Bounds::new(point(thumb_x, thumb_y), size(thumb_w, thumb_h));

    Some(ScrollbarMetrics {
        track,
        thumb,
        track_span: track_h,
        thumb_span: thumb_h,
        max_scroll: max_offset.y,
    })
}

fn horizontal_metrics(
    bounds: Bounds<Pixels>,
    offset: Point<Pixels>,
    max_offset: Point<Pixels>,
    has_vertical: bool,
) -> Option<ScrollbarMetrics> {
    if max_offset.x <= px(0.5) {
        return None;
    }
    let margin = px(SCROLLBAR_MARGIN_PX);
    let gutter = px(SCROLLBAR_GUTTER_PX);
    let thumb_h = px(SCROLLBAR_THUMB_THICKNESS_PX);
    let corner_reserve = if has_vertical { gutter } else { px(0.0) };
    let track_w = (bounds.size.width - margin * 2.0 - corner_reserve).max(px(0.0));
    if track_w <= px(4.0) {
        return None;
    }

    let track_y = bounds.bottom() - gutter;
    let track = Bounds::new(
        point(bounds.origin.x + margin, track_y),
        size(track_w, gutter),
    );

    let total_w = bounds.size.width + max_offset.x;
    let thumb_w = (track_w * (bounds.size.width / total_w))
        .max(px(SCROLLBAR_MIN_THUMB_PX))
        .min(track_w);
    let travel = (track_w - thumb_w).max(px(0.0));
    let ratio = if max_offset.x > px(0.0) {
        (-offset.x / max_offset.x).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_x = track.origin.x + travel * ratio;
    let thumb_y = bounds.bottom() - margin - thumb_h;
    let thumb = Bounds::new(point(thumb_x, thumb_y), size(thumb_w, thumb_h));

    Some(ScrollbarMetrics {
        track,
        thumb,
        track_span: track_w,
        thumb_span: thumb_w,
        max_scroll: max_offset.x,
    })
}

impl Element for ScrollView {
    type RequestLayoutState = ScrollViewLayoutState;
    type PrepaintState = ScrollViewPrepaint;

    fn id(&self) -> Option<ElementId> {
        Element::id(self.outer.as_ref().expect("ScrollView outer missing"))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.outer
            .as_ref()
            .expect("ScrollView outer missing")
            .source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        if let Some(content) = self.content.take() {
            self.outer_mut().extend([content.into_any()]);
        }

        // Persist the ScrollHandle BEFORE GPUI's `Interactivity::layout` runs so GPUI
        // binds `scroll_offset` directly to this handle's `Rc<RefCell<Point<Pixels>>>`.
        let state: SharedScrollState = if let Some(global_id) = id {
            let key = (window.window_handle().window_id(), global_id.clone());
            let registry = cx.default_global::<ScrollViewRegistry>();
            registry.entries.entry(key).or_default().clone()
        } else {
            Rc::default()
        };

        let mut outer = self.outer.take().expect("ScrollView outer missing");
        let handle = if let Some(user_handle) = &self.user_handle {
            user_handle.clone()
        } else {
            let h = state.borrow().handle.clone();
            outer = outer.track_scroll(&h);
            h
        };

        if self.isolate_scroll {
            let iso_handle = handle.clone();
            let allow_v = self.allows_vertical();
            let allow_h = self.allows_horizontal();
            outer = outer.on_scroll(move |_, _window, cx| {
                let max_offset = iso_handle.max_offset();
                let scrollable_v = allow_v && max_offset.y > px(0.5);
                let scrollable_h = allow_h && max_offset.x > px(0.5);
                if scrollable_v || scrollable_h {
                    cx.stop_propagation();
                }
            });
        }

        let (layout_id, outer_layout) = outer.request_layout(id, inspector_id, window, cx);
        self.outer = Some(outer);

        (
            layout_id,
            ScrollViewLayoutState {
                outer: outer_layout,
                state,
                handle,
            },
        )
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
        let outer_prepaint = self.outer_mut().prepaint(
            id,
            inspector_id,
            bounds,
            &mut request_layout.outer,
            window,
            cx,
        );

        let mut v_hitbox = None;
        let mut h_hitbox = None;
        if self.show_scrollbars {
            let handle = &request_layout.handle;
            let max_offset = handle.max_offset();
            let offset = handle.offset();
            let real_bounds = handle.bounds();
            let sb_bounds = if real_bounds.size.width > px(0.0) && real_bounds.size.height > px(0.0)
            {
                real_bounds
            } else {
                bounds
            };
            let has_v = self.allows_vertical() && max_offset.y > px(0.5);
            let has_h = self.allows_horizontal() && max_offset.x > px(0.5);

            if let Some(m) = has_v
                .then(|| vertical_metrics(sb_bounds, offset, max_offset, has_h))
                .flatten()
            {
                v_hitbox = Some(window.insert_hitbox(m.track, HitboxBehavior::Normal));
            }
            if let Some(m) = has_h
                .then(|| horizontal_metrics(sb_bounds, offset, max_offset, has_v))
                .flatten()
            {
                h_hitbox = Some(window.insert_hitbox(m.track, HitboxBehavior::Normal));
            }
        }

        ScrollViewPrepaint {
            outer: outer_prepaint,
            v_hitbox,
            h_hitbox,
        }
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
        self.outer_mut().paint(
            id,
            inspector_id,
            bounds,
            &mut request_layout.outer,
            &mut prepaint.outer,
            window,
            cx,
        );

        if !self.show_scrollbars {
            return;
        }

        let handle = &request_layout.handle;
        let max_offset = handle.max_offset();
        let offset = handle.offset();
        let real_bounds = handle.bounds();
        let paint_bounds = if real_bounds.size.width > px(0.0) && real_bounds.size.height > px(0.0)
        {
            real_bounds
        } else {
            bounds
        };

        let has_v = self.allows_vertical() && max_offset.y > px(0.5);
        let has_h = self.allows_horizontal() && max_offset.x > px(0.5);
        let v_metrics = if has_v {
            vertical_metrics(paint_bounds, offset, max_offset, has_h)
        } else {
            None
        };
        let h_metrics = if has_h {
            horizontal_metrics(paint_bounds, offset, max_offset, has_v)
        } else {
            None
        };

        let is_dark = Theme::current(cx).mode == ThemeMode::Dark;
        let track_color = if is_dark {
            rgba(0xffffff0f)
        } else {
            rgba(0x0f172a0f)
        };
        let thumb_idle = if is_dark {
            rgba(0xffffff47)
        } else {
            rgba(0x0f172a47)
        };
        let thumb_active = if is_dark {
            rgba(0xffffff7a)
        } else {
            rgba(0x0f172a7a)
        };

        let active_drag = request_layout.state.borrow().drag;
        let radius = px(SCROLLBAR_THUMB_THICKNESS_PX / 2.0);
        let current_view = window.current_view();

        if let Some(m) = v_metrics {
            let hovered = prepaint
                .v_hitbox
                .as_ref()
                .is_some_and(|hb| hb.is_hovered(window));
            let dragging = active_drag.is_some_and(|d| d.axis == DragAxis::Vertical);
            if let Some(hb) = &prepaint.v_hitbox {
                window.set_cursor_style(CursorStyle::Arrow, hb);
            }
            window.paint_quad(fill(m.track, track_color).corner_radii(radius));
            window.paint_quad(
                fill(
                    m.thumb,
                    if hovered || dragging {
                        thumb_active
                    } else {
                        thumb_idle
                    },
                )
                .corner_radii(radius),
            );

            if let Some(hb) = prepaint.v_hitbox.clone() {
                let state = request_layout.state.clone();
                let drag_handle = handle.clone();
                window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble
                        && ev.button == MouseButton::Left
                        && hb.is_hovered(window)
                    {
                        let mut st = state.borrow_mut();
                        let cur_offset = drag_handle.offset();
                        let new_offset = if m.thumb.contains(&ev.position) {
                            cur_offset
                        } else {
                            let travel = (m.track_span - m.thumb_span).max(px(1.0));
                            let target_thumb_top = (ev.position.y - m.track.origin.y
                                - m.thumb_span / 2.0)
                                .clamp(px(0.0), travel);
                            let ratio = target_thumb_top / travel;
                            let y = -(m.max_scroll * ratio);
                            let next = point(cur_offset.x, y);
                            drag_handle.set_offset(next);
                            next
                        };
                        st.drag = Some(ActiveDrag {
                            axis: DragAxis::Vertical,
                            start_mouse: ev.position,
                            start_offset: new_offset,
                        });
                        cx.notify(current_view);
                        cx.stop_propagation();
                    }
                });
            }
        }

        if let Some(m) = h_metrics {
            let hovered = prepaint
                .h_hitbox
                .as_ref()
                .is_some_and(|hb| hb.is_hovered(window));
            let dragging = active_drag.is_some_and(|d| d.axis == DragAxis::Horizontal);
            if let Some(hb) = &prepaint.h_hitbox {
                window.set_cursor_style(CursorStyle::Arrow, hb);
            }
            window.paint_quad(fill(m.track, track_color).corner_radii(radius));
            window.paint_quad(
                fill(
                    m.thumb,
                    if hovered || dragging {
                        thumb_active
                    } else {
                        thumb_idle
                    },
                )
                .corner_radii(radius),
            );

            if let Some(hb) = prepaint.h_hitbox.clone() {
                let state = request_layout.state.clone();
                let drag_handle = handle.clone();
                window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble
                        && ev.button == MouseButton::Left
                        && hb.is_hovered(window)
                    {
                        let mut st = state.borrow_mut();
                        let cur_offset = drag_handle.offset();
                        let new_offset = if m.thumb.contains(&ev.position) {
                            cur_offset
                        } else {
                            let travel = (m.track_span - m.thumb_span).max(px(1.0));
                            let target_thumb_left = (ev.position.x - m.track.origin.x
                                - m.thumb_span / 2.0)
                                .clamp(px(0.0), travel);
                            let ratio = target_thumb_left / travel;
                            let x = -(m.max_scroll * ratio);
                            let next = point(x, cur_offset.y);
                            drag_handle.set_offset(next);
                            next
                        };
                        st.drag = Some(ActiveDrag {
                            axis: DragAxis::Horizontal,
                            start_mouse: ev.position,
                            start_offset: new_offset,
                        });
                        cx.notify(current_view);
                        cx.stop_propagation();
                    }
                });
            }
        }

        if v_metrics.is_some() || h_metrics.is_some() {
            let move_state = request_layout.state.clone();
            let move_handle = handle.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _window, cx| {
                if phase == DispatchPhase::Capture
                    && let Some(drag) = move_state.borrow().drag
                {
                    match drag.axis {
                        DragAxis::Vertical => {
                            if let Some(m) = v_metrics {
                                let travel = (m.track_span - m.thumb_span).max(px(1.0));
                                let delta_px = ev.position.y - drag.start_mouse.y;
                                let delta_scroll = m.max_scroll * (delta_px / travel);
                                let next_y = (drag.start_offset.y - delta_scroll)
                                    .clamp(-m.max_scroll, px(0.0));
                                let cur = move_handle.offset();
                                move_handle.set_offset(point(cur.x, next_y));
                                cx.notify(current_view);
                                cx.stop_propagation();
                            }
                        }
                        DragAxis::Horizontal => {
                            if let Some(m) = h_metrics {
                                let travel = (m.track_span - m.thumb_span).max(px(1.0));
                                let delta_px = ev.position.x - drag.start_mouse.x;
                                let delta_scroll = m.max_scroll * (delta_px / travel);
                                let next_x = (drag.start_offset.x - delta_scroll)
                                    .clamp(-m.max_scroll, px(0.0));
                                let cur = move_handle.offset();
                                move_handle.set_offset(point(next_x, cur.y));
                                cx.notify(current_view);
                                cx.stop_propagation();
                            }
                        }
                    }
                }
            });

            let up_state = request_layout.state.clone();
            window.on_mouse_event(move |ev: &MouseUpEvent, phase, _window, cx| {
                if phase == DispatchPhase::Capture && ev.button == MouseButton::Left {
                    let mut st = up_state.borrow_mut();
                    if st.drag.is_some() {
                        st.drag = None;
                        cx.notify(current_view);
                        cx.stop_propagation();
                    }
                }
            });
        }
    }
}
