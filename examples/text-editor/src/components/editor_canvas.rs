use crate::services::{
    copy_active_buffer, open_file_dialog, paste_into_active_buffer, save_active_or_prompt,
};
use crate::state::{EditorPrefs, EditorStore};
use crate::theme::EditorPalette;
use seedx::gpui::{FocusHandle, KeyDownEvent};
use seedx::prelude::*;

/// Interactive multi-line editor surface with keyboard input, cursor, and line numbers.
pub struct EditorCanvas {
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EditorCanvas {
    pub fn new(cx: &mut Context<ViewHost<Self>>) -> Self {
        let mut subs = Vec::new();
        if let Some(store) = Shared::<EditorStore>::global(cx) {
            subs.push(cx.observe(store.entity(), |_, _, cx| cx.notify()));
        }
        if let Some(prefs) = Shared::<EditorPrefs>::global(cx) {
            subs.push(cx.observe(prefs.entity(), |_, _, cx| cx.notify()));
        }
        Self {
            focus: cx.focus_handle(),
            _subscriptions: subs,
        }
    }

    fn handle_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<ViewHost<Self>>) {
        let ks = &event.keystroke;
        let ctrl_or_cmd = ks.modifiers.control || ks.modifiers.platform;

        if ctrl_or_cmd {
            match ks.key.as_str() {
                "s" => save_active_or_prompt(cx),
                "o" => open_file_dialog(cx),
                "n" => {
                    if let Some(store) = Shared::<EditorStore>::global(cx) {
                        store.update(cx, |s| s.new_untitled());
                    }
                }
                "w" => {
                    if let Some(store) = Shared::<EditorStore>::global(cx) {
                        store.update(cx, |s| {
                            let idx = s.active_tab;
                            s.close_tab(idx);
                        });
                    }
                }
                "c" => copy_active_buffer(cx),
                "v" => paste_into_active_buffer(cx),
                _ => {}
            }
            return;
        }

        if ks.modifiers.alt {
            return;
        }

        let tab_spaces = Shared::<EditorPrefs>::global(cx)
            .map(|p| p.read(cx).tab_spaces)
            .unwrap_or(4);

        let Some(store) = Shared::<EditorStore>::global(cx) else {
            return;
        };

        store.update(cx, |s| {
            let Some(buf) = s.active_buffer_mut() else {
                return;
            };
            match ks.key.as_str() {
                "backspace" => buf.backspace(),
                "delete" => buf.delete(),
                "enter" => buf.insert_str("\n"),
                "tab" => buf.insert_str(&" ".repeat(tab_spaces)),
                "space" => buf.insert_str(" "),
                "left" => buf.move_left(),
                "right" => buf.move_right(),
                "up" => buf.move_up(),
                "down" => buf.move_down(),
                "home" => buf.move_home(),
                "end" => buf.move_end(),
                _ => {
                    if let Some(ch) = ks.key_char.as_deref()
                        && !ch.chars().any(char::is_control)
                    {
                        buf.insert_str(ch);
                    } else if ks.key.len() == 1 {
                        buf.insert_str(&ks.key);
                    }
                }
            }
        });
    }
}

impl View for EditorCanvas {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let c = theme.colors;
        let palette = EditorPalette::from_theme(&theme);
        let focused = self.focus.is_focused(cx.window);
        let focus = self.focus.clone();

        let prefs = Shared::<EditorPrefs>::global(cx.cx)
            .map(|p| p.get(cx.cx))
            .unwrap_or_default();

        let active_buf = Shared::<EditorStore>::global(cx.cx)
            .and_then(|s| s.read(cx.cx).active_buffer().cloned());

        let (content, cursor_pos) = match active_buf {
            Some(buf) => (buf.content, buf.cursor),
            None => (String::new(), 0),
        };

        let mut lines_ui = Vec::new();
        let mut offset = 0usize;
        let line_height = (prefs.font_size * 1.5).round();

        for (idx, line) in content.split('\n').enumerate() {
            let line_start = offset;
            let line_end = line_start + line.len();
            let has_cursor = cursor_pos >= line_start && cursor_pos <= line_end;
            let line_num = idx + 1;

            let line_content = if has_cursor && focused {
                let rel = (cursor_pos - line_start).min(line.len());
                let before = line[..rel].to_string();
                let after = line[rel..].to_string();
                row()
                    .align_center()
                    .when(!before.is_empty(), |el| {
                        el.child(text(before).size(prefs.font_size))
                    })
                    .child(
                        div()
                            .w(px(2.0))
                            .h(px(prefs.font_size + 4.0))
                            .bg(palette.cursor.to_gpui()),
                    )
                    .when(!after.is_empty(), |el| {
                        el.child(text(after).size(prefs.font_size))
                    })
                    .into_any_element()
            } else if line.is_empty() {
                div().h(px(line_height)).into_any_element()
            } else {
                text(line.to_string())
                    .size(prefs.font_size)
                    .into_any_element()
            };

            lines_ui.push(
                row()
                    .align_center()
                    .padding_x(12)
                    .raw(|d| {
                        d.w_full()
                            .min_h(px(line_height))
                            .when(has_cursor, |el| el.bg(palette.active_line.to_gpui()))
                    })
                    .when(prefs.show_line_numbers, |el| {
                        el.child(
                            div()
                                .w(px(46.0))
                                .pr_3()
                                .pl_1()
                                .rounded_sm()
                                .bg(palette.gutter_bg.to_gpui())
                                .text_xs()
                                .text_color(palette.gutter_text.to_gpui())
                                .child(line_num.to_string()),
                        )
                    })
                    .child(div().flex_1().child(line_content)),
            );

            offset = line_end + 1;
        }

        div()
            .id("editor-canvas")
            .track_focus(&self.focus)
            .flex_1()
            .size_full()
            .overflow_y_scroll()
            .bg(c.bg.to_gpui())
            .font_family("monospace")
            .cursor_text()
            .on_click(move |_, window, cx| {
                focus.focus(window, cx);
            })
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                this.handle_key_down(event, cx);
            }))
            .child(
                column()
                    .padding_y(12)
                    .gap(0)
                    .when(!focused, |el| {
                        el.child(container().padding_x(16).padding_y(6).child(
                            text("Click anywhere in the editor to focus and type...").muted(),
                        ))
                    })
                    .children(lines_ui),
            )
    }
}
