#[cfg(feature = "icons")]
use crate::icon::icon;
use gpui::prelude::FluentBuilder;
use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Refineable, RenderOnce, SharedString, StatefulInteractiveElement,
    StyleRefinement, Styled, Window, div,
};
use seedx_core::{View, ViewContext, ViewHost};
use seedx_theme::Theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Visual variants for [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// Interactive button component supporting Seedx `ViewContext` actions and raw GPUI handlers.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    #[cfg(feature = "icons")]
    icon_bytes: Option<&'static [u8]>,
    variant: ButtonVariant,
    active: bool,
    full_width: bool,
    style: StyleRefinement,
    on_click: Option<ClickHandler>,
}

/// Creates a primary [`Button`] whose default element ID derives from its label.
pub fn button(label: impl Into<SharedString>) -> Button {
    let label = label.into();
    Button {
        id: ElementId::Name(label.clone()),
        label,
        #[cfg(feature = "icons")]
        icon_bytes: None,
        variant: ButtonVariant::Primary,
        active: false,
        full_width: false,
        style: StyleRefinement::default(),
        on_click: None,
    }
}

impl Button {
    /// Overrides the element ID (useful when rendering multiple buttons with the same label).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Attaches an embedded SVG icon before the button label (requires `icons` feature).
    #[cfg(feature = "icons")]
    pub fn icon(mut self, svg_bytes: &'static [u8]) -> Self {
        self.icon_bytes = Some(svg_bytes);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }

    pub fn secondary(self) -> Self {
        self.variant(ButtonVariant::Secondary)
    }

    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }

    pub fn danger(self) -> Self {
        self.variant(ButtonVariant::Danger)
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Registers a click callback against the enclosing [`View`] and automatically refreshes it.
    pub fn on_click<V: View>(
        mut self,
        cx: &ViewContext<V>,
        handler: impl Fn(&mut V) + 'static,
    ) -> Self {
        let listener = cx.action(handler);
        self.on_click = Some(Box::new(listener));
        self
    }

    /// Registers a click callback with full access to `ClickEvent`, `Window`, and GPUI `Context`.
    pub fn on_click_event<V: View>(
        mut self,
        cx: &ViewContext<V>,
        handler: impl Fn(&mut V, &ClickEvent, &mut Window, &mut Context<ViewHost<V>>) + 'static,
    ) -> Self {
        let listener = cx.listener(handler);
        self.on_click = Some(Box::new(listener));
        self
    }

    /// Registers a raw GPUI click callback (works without a `ViewContext`).
    pub fn on_raw_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = theme.colors;

        let (bg, hover_bg, text_color, border_color) = match self.variant {
            ButtonVariant::Primary => (c.primary, c.primary_hover, seedx_theme::Color::WHITE, None),
            ButtonVariant::Secondary => (c.surface, c.surface_hover, c.text, Some(c.border)),
            ButtonVariant::Ghost if self.active => {
                (c.accent_soft, c.accent_soft, c.text, Some(c.border))
            }
            ButtonVariant::Ghost => (c.sidebar, c.surface_hover, c.text_muted, None),
            ButtonVariant::Danger => (c.danger, c.danger_hover, seedx_theme::Color::WHITE, None),
        };

        let el = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .px_4()
            .py_2()
            .rounded_md()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .bg(bg.to_gpui())
            .text_color(text_color.to_gpui())
            .cursor_pointer()
            .when(self.full_width, |el| el.w_full())
            .when_some(border_color, |el, border| {
                el.border_1().border_color(border.to_gpui())
            })
            .hover(move |style| {
                let style = style.bg(hover_bg.to_gpui());
                if self.variant == ButtonVariant::Ghost {
                    style.text_color(c.text.to_gpui())
                } else {
                    style
                }
            })
            .when_some(self.on_click, |el, handler| {
                el.on_click(move |event, window, cx| handler(event, window, cx))
            });

        #[cfg(feature = "icons")]
        let el = el.when_some(self.icon_bytes, |el, bytes| {
            el.child(icon(bytes).size(15).color(text_color))
        });

        let mut el = el.child(self.label);
        el.style().refine(&self.style);
        el
    }
}
