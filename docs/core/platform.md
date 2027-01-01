# Platform & Native OS Integrations

Because Seedx re-exports GPUI (`seedx::gpui`), applications have full access to native OS dialogs, clipboard, file manager integration, keyboard events, and GPUI's foreground/background task executors.

All examples below are implemented and running in `examples/text-editor/src/services/platform_service.rs` and `examples/text-editor/src/components/editor_canvas.rs`.

## 1. Native OS File Open & Folder Picker Dialogs

`cx.prompt_for_paths(...)` opens the platform's native file/directory dialog asynchronously and returns a `oneshot::Receiver`:

```rust
use seedx::gpui::{App, PathPromptOptions};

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
                // Read file with std::fs and update Shared<EditorStore>
            });
        }
    })
    .detach();
}
```

Set `directories: true, files: false` to pick a workspace folder.

## 2. Native OS Save As Dialog

```rust
let receiver = cx.prompt_for_new_path(&workspace_dir, suggested_name.as_deref());
cx.spawn(async move |cx| {
    if let Ok(Ok(Some(path))) = receiver.await {
        cx.update(|cx| {
            // Write file to `path`
        });
    }
})
.detach();
```

## 3. System Clipboard

```rust
use seedx::gpui::ClipboardItem;

// Write
cx.write_to_clipboard(ClipboardItem::new_string(text));

// Read
if let Some(pasted) = cx.read_from_clipboard().and_then(|item| item.text()) {
    // Insert at cursor
}
```

## 4. OS File Manager & System Open

```rust
cx.reveal_path(&path);       // Highlight file in Finder / File Manager
cx.open_with_system(&path);  // Open with default OS application
```

## 5. Keyboard Handling & Focus

Attach a `FocusHandle` (`cx.focus_handle()`) to any interactive `div()`:

```rust
div()
    .id("editor-canvas")
    .track_focus(&self.focus)
    .on_click(move |_, window, cx| focus.focus(window, cx))
    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
        let ks = &event.keystroke;
        if (ks.modifiers.control || ks.modifiers.platform) && ks.key == "s" {
            // Save file
        }
    }))
```

## 6. Desktop Launcher & Taskbar App Icon (Linux Wayland / X11)

See [Icons & App Launcher](../ui/icons.md) for configuring `[app] identifier` + `[app] icon` in `Seedx.toml` and running `seedx install` to register your app icon in the OS launcher and panel.
