pub fn cargo_toml(app_name: &str, seedx_path: Option<&str>) -> String {
    let seedx_dep = match seedx_path {
        Some(path) => format!(r#"seedx = {{ path = "{path}/crates/seedx" }}"#),
        None => r#"seedx = "0.1.1""#.to_string(),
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
width = 880
height = 560
min_width = 520
min_height = 400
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
        r#"use crate::layouts::AppLayout;
use seedx::prelude::*;

pub fn run() {{
    App::new()
        .title("{app_name}")
        .root(AppLayout::new)
        .run();
}}
"#
    )
}

pub fn layouts_mod() -> &'static str {
    "pub mod app_layout;\n\npub use app_layout::AppLayout;\n"
}

pub fn app_layout() -> &'static str {
    r#"use crate::pages::HomePage;
use seedx::prelude::*;

pub struct AppLayout {
    home: Component<HomePage>,
}

impl AppLayout {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        Self {
            home: cx.mount(|_| HomePage::default()),
        }
    }
}

impl View for AppLayout {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let c = cx.theme().colors;

        scroll_view("app-scroll")
            .vertical()
            .fill()
            .padding(24)
            .background(c.bg)
            .child(
                column()
                    .fill_width()
                    .center()
                    .child(container().fill_width().max_width(480).child(self.home.clone())),
            )
    }
}
"#
}

pub fn pages_mod() -> &'static str {
    "pub mod home;\n\npub use home::HomePage;\n"
}

pub fn home_page() -> &'static str {
    r#"use crate::components::IncrementButton;
use seedx::prelude::*;

#[derive(Default)]
pub struct HomePage {
    count: State<u32>,
}

impl View for HomePage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let c = cx.theme().colors;

        container()
            .fill()
            .padding(24)
            .rounded(12)
            .background(c.surface)
            .border(1, c.border)
            .child(
                column()
                    .gap(12)
                    .child(text("Welcome to Seedx").size(22).bold())
                    .child(text("Edit src/pages/home.rs to start building your app.").muted())
                    .child(text(self.count.get()).size(32).bold())
                    .child(IncrementButton::new(cx, |this| {
                        this.count.update(|n| *n += 1);
                    })),
            )
    }
}
"#
}

pub fn components_mod() -> &'static str {
    "pub mod button;\n\npub use button::IncrementButton;\n"
}

pub fn button_component() -> &'static str {
    r#"use seedx::prelude::*;

/// Simple reusable increment button component.
pub struct IncrementButton {
    inner: Button,
}

impl IncrementButton {
    pub fn new<V: View>(cx: &ViewContext<V>, on_click: impl Fn(&mut V) + 'static) -> Self {
        Self {
            inner: button("Increment").primary().on_click(cx, on_click),
        }
    }
}

impl IntoElement for IncrementButton {
    type Element = <Button as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        self.inner.into_element()
    }
}
"#
}

pub fn state_mod() -> &'static str {
    "// Place application state and routes here.\n"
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
