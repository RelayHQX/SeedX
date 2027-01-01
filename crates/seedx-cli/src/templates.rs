pub fn cargo_toml(app_name: &str, seedx_path: Option<&str>) -> String {
    let seedx_dep = match seedx_path {
        Some(path) => format!(r#"seedx = {{ path = "{path}/crates/seedx" }}"#),
        None => r#"seedx = "0.1.0""#.to_string(),
    };
    format!(
        r#"[package]
name = "{app_name}"
version = "0.1.0"
edition = "2024"

[dependencies]
{seedx_dep}
"#
    )
}

pub fn cargo_config_toml() -> &'static str {
    "[env]\nRUST_FONTCONFIG_DLOPEN = \"1\"\n"
}

pub fn seed_toml(app_name: &str) -> String {
    format!(
        r#"[app]
name = "{app_name}"
version = "0.1.0"
identifier = "com.example.{ident}"
# icon = "assets/icons/app-icon.png"

[window]
title = "{app_name}"
width = 1100
height = 720
min_width = 640
min_height = 480
resizable = true
decorations = true
centered = true

[ui]
theme = "dark"
font = "Inter"

[build]
target = "native"
"#,
        ident = app_name.replace('-', "_")
    )
}

pub fn main_rs() -> &'static str {
    r#"mod app;
mod components;
mod layouts;
mod pages;
mod services;
mod state;
mod theme;

fn main() {
    app::run();
}
"#
}

pub fn app_rs(app_name: &str) -> String {
    format!(
        r#"use crate::layouts::DashboardLayout;
use seedx::prelude::*;

pub fn run() {{
    App::new()
        .title("{app_name}")
        .root(DashboardLayout::new)
        .run();
}}
"#
    )
}

pub fn layouts_mod() -> &'static str {
    "pub mod dashboard;\n\npub use dashboard::DashboardLayout;\n"
}

pub fn dashboard_layout() -> &'static str {
    r#"use crate::components::Sidebar;
use crate::pages::{HomePage, SettingsPage};
use crate::state::Route;
use seedx::prelude::*;

pub struct DashboardLayout {
    home: Component<HomePage>,
    settings: Component<SettingsPage>,
    _subscriptions: Vec<Subscription>,
}

impl Default for DashboardLayout {
    fn default() -> Self {
        panic!("Use App::root or App::window_with to construct DashboardLayout with ViewContext");
    }
}

impl DashboardLayout {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        Router::init(Route::Home, cx.cx);
        let sub = Router::<Route>::observe(cx.cx).into_iter().collect();

        Self {
            home: cx.mount(|_| HomePage::default()),
            settings: cx.mount(|_| SettingsPage::default()),
            _subscriptions: sub,
        }
    }
}

impl View for DashboardLayout {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let active = Router::<Route>::current(cx.cx).unwrap_or(Route::Home);
        let c = cx.theme().colors;

        row()
            .fill()
            .background(c.bg)
            .child(Sidebar::new(active))
            .child(
                column()
                    .fill()
                    .padding(24)
                    .gap(20)
                    .child(text(active.label()).size(24).bold())
                    .child(divider())
                    .child(match active {
                        Route::Home => self.home.clone().into_any_element(),
                        Route::Settings => self.settings.clone().into_any_element(),
                    }),
            )
    }
}
"#
}

pub fn pages_mod() -> &'static str {
    "pub mod home;\npub mod settings;\n\npub use home::HomePage;\npub use settings::SettingsPage;\n"
}

pub fn home_page() -> &'static str {
    r#"use seedx::prelude::*;

#[derive(Default)]
pub struct HomePage {
    count: State<u32>,
}

impl View for HomePage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        card()
            .title("Welcome to Seedx")
            .subtitle("Edit src/pages/home.rs to start building.")
            .child(text(self.count.get()).size(28).bold())
            .child(
                button("Increment").on_click(cx, |this| {
                    this.count.update(|n| *n += 1);
                }),
            )
    }
}
"#
}

pub fn settings_page() -> &'static str {
    r#"use seedx::prelude::*;

#[derive(Default)]
pub struct SettingsPage;

impl View for SettingsPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let is_dark = cx.theme().mode == ThemeMode::Dark;
        card()
            .title("Settings")
            .subtitle("Switch themes using Seedx's global Theme system.")
            .child(
                row()
                    .gap(8)
                    .child(
                        button("Dark Theme")
                            .variant(if is_dark {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .on_raw_click(|_, _, cx| {
                                cx.set_global(Theme::dark());
                                cx.refresh_windows();
                            }),
                    )
                    .child(
                        button("Light Theme")
                            .variant(if !is_dark {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .on_raw_click(|_, _, cx| {
                                cx.set_global(Theme::light());
                                cx.refresh_windows();
                            }),
                    ),
            )
    }
}
"#
}

pub fn components_mod() -> &'static str {
    "pub mod sidebar;\n\npub use sidebar::Sidebar;\n"
}

pub fn sidebar_component() -> &'static str {
    r#"use crate::state::Route;
use seedx::prelude::*;

pub struct Sidebar {
    active: Route,
}

impl Sidebar {
    pub fn new(active: Route) -> Self {
        Self { active }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, cx: &mut seedx::gpui::App) -> impl IntoElement {
        let c = Theme::current(cx).colors;

        column()
            .width(220)
            .padding(16)
            .gap(12)
            .background(c.sidebar)
            .raw(|d| d.h_full().border_r_1().border_color(c.border.to_gpui()))
            .child(text("Seedx App").size(16).semibold())
            .child(divider())
            .child(column().gap(4).children(Route::ALL.iter().copied().map(|r| {
                button(r.label())
                    .ghost()
                    .active(r == self.active)
                    .full_width()
                    .on_raw_click(move |_, _, cx| Router::go(r, cx))
            })))
    }
}

seedx::into_element!(Sidebar);
"#
}

pub fn state_mod() -> &'static str {
    r#"#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Settings,
}

impl Route {
    pub const ALL: &'static [Route] = &[Route::Home, Route::Settings];

    pub fn label(self) -> &'static str {
        match self {
            Route::Home => "Home",
            Route::Settings => "Settings",
        }
    }
}
"#
}

pub fn services_mod() -> &'static str {
    "// Place networking, database, and business logic modules here.\n"
}

pub fn theme_mod() -> &'static str {
    "// Extend or customize Seedx theme tokens here.\n"
}

pub fn component_stub(struct_name: &str) -> String {
    format!(
        r#"use seedx::prelude::*;

pub struct {struct_name};

impl RenderOnce for {struct_name} {{
    fn render(self, _window: &mut Window, _cx: &mut seedx::gpui::App) -> impl IntoElement {{
        container()
            .padding(12)
            .child(text("{struct_name}"))
    }}
}}

seedx::into_element!({struct_name});
"#
    )
}

pub fn page_stub(struct_name: &str) -> String {
    format!(
        r#"use seedx::prelude::*;

#[derive(Default)]
pub struct {struct_name};

impl View for {struct_name} {{
    fn view(&mut self, _cx: &mut ViewContext<Self>) -> impl IntoElement {{
        column()
            .gap(12)
            .child(text("{struct_name}").size(24).bold())
    }}
}}
"#
    )
}
