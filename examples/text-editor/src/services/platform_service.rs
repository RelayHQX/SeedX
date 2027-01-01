use crate::state::EditorStore;
use seedx::gpui::{App, ClipboardItem, PathPromptOptions};
use seedx::prelude::*;
use std::path::PathBuf;

/// Opens a native OS file picker dialog and loads the selected file into `EditorStore`.
pub fn open_file_dialog(cx: &mut App) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some("Open File".into()),
    });

    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(paths))) = receiver.await
            && let Some(path) = paths.into_iter().next()
        {
            cx.update(|cx| {
                if let Some(store) = Shared::<EditorStore>::global(cx) {
                    store.update(cx, |s| {
                        if let Err(err) = s.open_file(&path) {
                            s.status_message = format!("Open failed: {err}");
                        }
                    });
                }
            });
        }
    })
    .detach();
}

/// Opens a native OS directory picker dialog and switches the workspace sidebar folder.
pub fn open_folder_dialog(cx: &mut App) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some("Open Workspace Folder".into()),
    });

    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(paths))) = receiver.await
            && let Some(dir) = paths.into_iter().next()
        {
            cx.update(|cx| {
                if let Some(store) = Shared::<EditorStore>::global(cx) {
                    store.update(cx, |s| s.set_workspace_dir(dir));
                }
            });
        }
    })
    .detach();
}

/// Saves the active buffer if it already has a path; otherwise triggers Save As.
pub fn save_active_or_prompt(cx: &mut App) {
    let Some(store) = Shared::<EditorStore>::global(cx) else {
        return;
    };

    let mut needs_save_as = false;
    store.update(cx, |s| match s.save_active() {
        Ok(true) => {}
        Ok(false) => needs_save_as = true,
        Err(err) => s.status_message = format!("Save failed: {err}"),
    });

    if needs_save_as {
        save_as_dialog(cx);
    }
}

/// Opens a native OS Save As dialog and writes the active buffer to the chosen path.
pub fn save_as_dialog(cx: &mut App) {
    let Some(store) = Shared::<EditorStore>::global(cx) else {
        return;
    };
    let (dir, suggested): (PathBuf, Option<String>) = {
        let s = store.read(cx);
        let suggested = s.active_buffer().map(|b| b.title.clone());
        (s.workspace_dir.clone(), suggested)
    };

    let receiver = cx.prompt_for_new_path(&dir, suggested.as_deref());

    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(path))) = receiver.await {
            cx.update(|cx| {
                if let Some(store) = Shared::<EditorStore>::global(cx) {
                    store.update(cx, |s| {
                        if let Err(err) = s.save_active_as(path) {
                            s.status_message = format!("Save As failed: {err}");
                        }
                    });
                }
            });
        }
    })
    .detach();
}

/// Copies the active buffer contents to the OS clipboard.
pub fn copy_active_buffer(cx: &mut App) {
    let Some(store) = Shared::<EditorStore>::global(cx) else {
        return;
    };
    let Some(content) = store.read(cx).active_buffer().map(|b| b.content.clone()) else {
        return;
    };
    cx.write_to_clipboard(ClipboardItem::new_string(content));
    store.update(cx, |s| {
        s.status_message = "Copied buffer to clipboard".to_string();
    });
}

/// Pastes text from the OS clipboard at the active buffer cursor.
pub fn paste_into_active_buffer(cx: &mut App) {
    let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
        return;
    };
    if let Some(store) = Shared::<EditorStore>::global(cx) {
        store.update(cx, |s| {
            if let Some(buf) = s.active_buffer_mut() {
                buf.insert_str(&text);
                s.status_message = "Pasted from clipboard".to_string();
            }
        });
    }
}

/// Reveals the active file in the OS file manager.
pub fn reveal_active_file(cx: &mut App) {
    let Some(store) = Shared::<EditorStore>::global(cx) else {
        return;
    };
    let path = store.read(cx).active_buffer().and_then(|b| b.path.clone());
    if let Some(path) = path {
        cx.reveal_path(&path);
    }
}
