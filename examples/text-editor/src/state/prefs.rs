/// Top-level routes in SeedxPad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Editor,
    Settings,
}

impl Route {
    pub fn label(self) -> &'static str {
        match self {
            Route::Editor => "Editor",
            Route::Settings => "Settings",
        }
    }
}

/// Shared editor preferences stored in `Shared<EditorPrefs>`.
#[derive(Clone, Debug)]
pub struct EditorPrefs {
    pub font_size: f32,
    pub show_line_numbers: bool,
    pub show_sidebar: bool,
    pub tab_spaces: usize,
}

impl Default for EditorPrefs {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            show_line_numbers: true,
            show_sidebar: true,
            tab_spaces: 4,
        }
    }
}
