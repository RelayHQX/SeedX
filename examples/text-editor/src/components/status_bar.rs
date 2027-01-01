use crate::state::EditorStore;
use seedx::prelude::*;

pub struct StatusBar;

impl RenderOnce for StatusBar {
    fn render(self, _window: &mut Window, cx: &mut seedx::gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;
        let Some(store) = Shared::<EditorStore>::global(cx) else {
            return row().into_div();
        };
        let state = store.get(cx);
        let (line, col, lines, dirty, path_label) = match state.active_buffer() {
            Some(buf) => {
                let (line, col) = buf.line_col();
                let path_str = buf
                    .path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Unsaved buffer".to_string());
                (line, col, buf.line_count(), buf.dirty, path_str)
            }
            None => (1, 1, 1, false, "No buffer".to_string()),
        };

        row()
            .padding_x(16)
            .padding_y(6)
            .gap(16)
            .align_center()
            .background(c.sidebar)
            .raw(|d| d.w_full().border_t_1().border_color(c.border.to_gpui()))
            .child(text(state.status_message).size(12).muted())
            .child(spacer())
            .child(text(path_label).size(12).muted())
            .child(
                text(if dirty { "Modified" } else { "Saved" })
                    .size(12)
                    .muted(),
            )
            .child(
                text(format!("Ln {line}, Col {col} • {lines} lines"))
                    .size(12)
                    .muted(),
            )
            .child(
                text("Ctrl+S Save • Ctrl+O Open • Ctrl+V Paste")
                    .size(12)
                    .muted(),
            )
            .into_div()
    }
}

seedx::into_element!(StatusBar);
