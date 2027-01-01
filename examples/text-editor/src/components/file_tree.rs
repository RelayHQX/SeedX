use crate::state::EditorStore;
use crate::theme::icons;
use seedx::prelude::*;
use std::path::PathBuf;

pub struct FileTree {
    pub workspace_dir: PathBuf,
}

impl FileTree {
    pub fn new(workspace_dir: PathBuf) -> Self {
        Self { workspace_dir }
    }
}

impl RenderOnce for FileTree {
    fn render(self, _window: &mut Window, cx: &mut seedx::gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;
        let Some(store) = Shared::<EditorStore>::global(cx) else {
            return column().width(240).into_div();
        };
        let state = store.get(cx);
        let active_path = state.active_buffer().and_then(|b| b.path.clone());
        let parent_dir = self.workspace_dir.parent().map(PathBuf::from);
        let dir_label = self
            .workspace_dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.workspace_dir.display().to_string());

        column()
            .width(240)
            .padding(12)
            .gap(8)
            .background(c.sidebar)
            .raw(|d| d.h_full().border_r_1().border_color(c.border.to_gpui()))
            .child(
                row()
                    .justify_between()
                    .align_center()
                    .child(text(format!("FILES • {dir_label}")).size(12).semibold())
                    .when_some(parent_dir, |el, parent| {
                        el.child(
                            button("..")
                                .id("dir-up")
                                .ghost()
                                .on_raw_click(move |_, _, cx| {
                                    if let Some(store) = Shared::<EditorStore>::global(cx) {
                                        store.update(cx, |s| s.set_workspace_dir(parent.clone()));
                                    }
                                }),
                        )
                    }),
            )
            .child(divider())
            .child(
                div()
                    .id("file-tree-scroll")
                    .flex_1()
                    .w_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(state.entries.into_iter().map(|entry| {
                        let is_selected = active_path.as_ref() == Some(&entry.path);
                        let path = entry.path.clone();
                        let entry_icon = if entry.is_dir {
                            icons::FOLDER
                        } else {
                            icons::FILE
                        };
                        let id: SharedString = format!("entry-{}", path.display()).into();

                        button(entry.name)
                            .id(id)
                            .icon(entry_icon)
                            .ghost()
                            .active(is_selected)
                            .full_width()
                            .on_raw_click(move |_, _, cx| {
                                if let Some(store) = Shared::<EditorStore>::global(cx) {
                                    store.update(cx, |s| {
                                        if entry.is_dir {
                                            s.set_workspace_dir(path.clone());
                                        } else if let Err(err) = s.open_file(&path) {
                                            s.status_message = format!("Open failed: {err}");
                                        }
                                    });
                                }
                            })
                    })),
            )
            .into_div()
    }
}

seedx::into_element!(FileTree);
