use crate::components::section_panel;
use crate::theme::ShowcasePalette;
use seedx::prelude::*;
use seedx_colors::ColorsExt;

pub struct InputPage {
    name_input: InputState,
    secret_input: InputState,
    last_submitted: State<String>,
    last_key: State<String>,
    raw_focus: FocusHandle,
}

impl InputPage {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        Self {
            name_input: InputState::new("Seedx Developer"),
            secret_input: InputState::default(),
            last_submitted: state("Press Enter inside the input".to_string()),
            last_key: state("Click box & press any key".to_string()),
            raw_focus: cx.focus_handle(),
        }
    }
}

impl View for InputPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let c = theme.colors;
        let p = cx.palette();
        let sp = ShowcasePalette::from_app(&theme, p);
        let name_state = self.name_input.clone();
        let submit_state = self.last_submitted.clone();
        let focus_target = self.name_input.clone();
        let clear_target = self.name_input.clone();
        let stacked = cx.viewport_size().width < px(860.0);

        let name_field = column()
            .fill_width()
            .raw(|d| d.min_w_0())
            .gap(6)
            .when(!stacked, |col| col.raw(|d| d.flex_1()))
            .child(
                text("Standard Input (.on_submit + .radius)")
                    .size(12)
                    .muted(),
            )
            .child(
                input("demo-name", &self.name_input, cx)
                    .placeholder("Type your name and press Enter...")
                    .radius(8)
                    .on_submit(move |val, _cx| {
                        submit_state.set(format!("Submitted: {val}"));
                    }),
            );

        let secret_field = column()
            .fill_width()
            .raw(|d| d.min_w_0())
            .gap(6)
            .when(!stacked, |col| col.raw(|d| d.flex_1()))
            .child(text("Masked Input (.masked(true))").size(12).muted())
            .child(
                input("demo-secret", &self.secret_input, cx)
                    .placeholder("Secret token...")
                    .masked(true)
                    .bordered(1, p.indigo.s500),
            );

        section_panel(
            "Input, InputState & GPUI Focus",
            "Live text field, masked password field, on_submit, and raw GPUI key capture",
        )
        .child(
            column()
                .fill_width()
                .raw(|d| d.min_w_0())
                .gap(12)
                .child(if stacked {
                    column()
                        .fill_width()
                        .raw(|d| d.min_w_0())
                        .gap(12)
                        .child(name_field)
                        .child(secret_field)
                        .into_any_element()
                } else {
                    row()
                        .fill_width()
                        .raw(|d| d.min_w_0())
                        .gap(12)
                        .align_center()
                        .child(name_field)
                        .child(secret_field)
                        .into_any_element()
                })
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .gap(10)
                        .align_center()
                        .child(
                            button("Focus Name Input")
                                .secondary()
                                .background(c.accent_soft)
                                .bordered(1, c.border)
                                .on_raw_click(move |_, window, cx| {
                                    focus_target.focus(window, cx);
                                }),
                        )
                        .child(
                            button("Clear")
                                .secondary()
                                .background(c.accent_soft)
                                .bordered(1, c.border)
                                .on_raw_click(move |_, _, _| {
                                    clear_target.clear();
                                }),
                        )
                        .child(text(format!("Live: \"{}\"", name_state.get())).size(13))
                        .child(text(&self.last_submitted).size(13).color(sp.success_soft)),
                )
                .child(
                    column()
                        .id("raw-key-box")
                        .fill_width()
                        .padding(14)
                        .radius(8)
                        .background(c.bg)
                        .bordered(
                            1,
                            if self.raw_focus.is_focused(cx.window) {
                                Color::WHITE
                            } else {
                                c.border
                            },
                        )
                        .track_focus(&self.raw_focus)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.raw_focus.focus(window, cx);
                        }))
                        .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, _| {
                            this.last_key
                                .set(format!("Last GPUI keystroke: {}", ev.keystroke.key));
                        }))
                        .child(
                            text("Interactive GPUI Focus Box (column().id(...).track_focus(...))")
                                .semibold(),
                        )
                        .child(text(&self.last_key).muted().size(13)),
                ),
        )
    }
}
