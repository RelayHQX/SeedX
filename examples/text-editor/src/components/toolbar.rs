use crate::services::{
    open_file_dialog, open_folder_dialog, reveal_active_file, save_active_or_prompt, save_as_dialog,
};
use crate::state::{EditorPrefs, EditorStore, Route};
use crate::theme::icons;
use seedx::prelude::*;

pub struct Toolbar {
    pub active_route: Route,
}

impl Toolbar {
    pub fn new(active_route: Route) -> Self {
        Self { active_route }
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _window: &mut Window, cx: &mut seedx::gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;

        row()
            .width(1200)
            .padding_x(16)
            .padding_y(10)
            .gap(8)
            .align_center()
            .background(c.sidebar)
            .raw(|d| d.w_full().border_b_1().border_color(c.border.to_gpui()))
            .child(text("SeedxPad").size(16).bold())
            .child(badge("GPUI Native"))
            .child(space(8))
            .child(
                button("New")
                    .icon(icons::FILE_PLUS)
                    .secondary()
                    .on_raw_click(|_, _, cx| {
                        if let Some(store) = Shared::<EditorStore>::global(cx) {
                            store.update(cx, |s| s.new_untitled());
                        }
                        Router::go(Route::Editor, cx);
                    }),
            )
            .child(
                button("Open File...")
                    .icon(icons::FILE)
                    .secondary()
                    .on_raw_click(|_, _, cx| {
                        open_file_dialog(cx);
                        Router::go(Route::Editor, cx);
                    }),
            )
            .child(
                button("Open Folder...")
                    .icon(icons::FOLDER_OPEN)
                    .secondary()
                    .on_raw_click(|_, _, cx| {
                        open_folder_dialog(cx);
                        Router::go(Route::Editor, cx);
                    }),
            )
            .child(
                button("Save")
                    .icon(icons::SAVE)
                    .primary()
                    .on_raw_click(|_, _, cx| {
                        save_active_or_prompt(cx);
                    }),
            )
            .child(
                button("Save As...")
                    .icon(icons::SAVE)
                    .secondary()
                    .on_raw_click(|_, _, cx| {
                        save_as_dialog(cx);
                    }),
            )
            .child(
                button("Reveal")
                    .icon(icons::REVEAL)
                    .ghost()
                    .on_raw_click(|_, _, cx| {
                        reveal_active_file(cx);
                    }),
            )
            .child(spacer())
            .child(
                button("Sidebar")
                    .icon(icons::SIDEBAR)
                    .ghost()
                    .on_raw_click(|_, _, cx| {
                        if let Some(prefs) = Shared::<EditorPrefs>::global(cx) {
                            prefs.update(cx, |p| p.show_sidebar = !p.show_sidebar);
                        }
                    }),
            )
            .child(
                button(Route::Editor.label())
                    .icon(icons::CODE)
                    .ghost()
                    .active(self.active_route == Route::Editor)
                    .on_raw_click(|_, _, cx| Router::go(Route::Editor, cx)),
            )
            .child(
                button(Route::Settings.label())
                    .icon(icons::SETTINGS)
                    .ghost()
                    .active(self.active_route == Route::Settings)
                    .on_raw_click(|_, _, cx| Router::go(Route::Settings, cx)),
            )
    }
}

seedx::into_element!(Toolbar);
