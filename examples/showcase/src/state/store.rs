use seedx::prelude::*;

/// App-wide reactive state shared across the layout, pages, components, and services.
#[derive(Clone, Debug)]
pub struct ShowcaseStore {
    pub shared_clicks: u32,
    pub selected_swatch_name: String,
    pub selected_swatch_color: Color,
    pub last_docs_opened: Option<String>,
}

impl Default for ShowcaseStore {
    fn default() -> Self {
        Self {
            shared_clicks: 0,
            selected_swatch_name: "blue-500".to_string(),
            selected_swatch_color: seedx_colors::palette::blue::S500,
            last_docs_opened: None,
        }
    }
}
