use crate::state::ShowcaseStore;
use seedx::prelude::*;

/// Opens a GitHub documentation URL in the system browser and records it in `Shared<ShowcaseStore>`.
pub fn open_docs_url(url: &str, cx: &mut gpui::App) {
    cx.open_url(url);
    if let Some(store) = Shared::<ShowcaseStore>::global(cx) {
        let label = url
            .strip_prefix("https://github.com/RelayHQX/seedx/")
            .unwrap_or(url)
            .to_string();
        store.update(cx, |s| {
            s.last_docs_opened = Some(label);
        });
    }
}
