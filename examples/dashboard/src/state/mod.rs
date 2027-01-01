#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Counter,
    Settings,
}

impl Route {
    pub const ALL: &'static [Route] = &[Route::Home, Route::Counter, Route::Settings];

    pub fn label(self) -> &'static str {
        match self {
            Route::Home => "Home",
            Route::Counter => "Counter",
            Route::Settings => "Settings",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Route::Home => "Overview and quick actions",
            Route::Counter => "Local reactive State<T> demo",
            Route::Settings => "Theme, Input, and Shared<T> state",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct AppSession {
    pub username: String,
}
