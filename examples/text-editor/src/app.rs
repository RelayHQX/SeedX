use crate::layouts::WorkspaceLayout;
use crate::state::{EditorPrefs, EditorStore};
use crate::theme::icons;
use seedx::prelude::*;

pub fn run() {
    let config = SeedxConfig::from_file("examples/text-editor/Seedx.toml")
        .unwrap_or_else(|_| SeedxConfig::load_or_default());

    App::new()
        .config(config)
        .icon_png(icons::APP_ICON)
        .setup(|cx| {
            let mut store = EditorStore::initialize();
            if let Some(arg) = std::env::args_os().nth(1) {
                let path = std::path::PathBuf::from(arg);
                if path.is_file() {
                    let _ = store.open_file(&path);
                }
            }
            Shared::global_init(store, cx);
            Shared::global_init(EditorPrefs::default(), cx);
        })
        .root(WorkspaceLayout::new)
        .run();
}
