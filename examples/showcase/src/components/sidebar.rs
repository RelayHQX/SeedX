use crate::services::docs_service;
use crate::state::{GITHUB_DOCS_URL, GITHUB_REPO_URL, Section, ShowcaseStore};
use crate::theme::assets::{BOOK_SVG, DEMO_PNG, EXTERNAL_SVG, SUN_SVG};
use crate::theme::black_white10_theme;
use seedx::prelude::*;
use seedx_colors::{ColorsPlugin, Palette};

pub struct Sidebar {
    pub active: Section,
    pub compact: bool,
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = theme.colors;
        let is_dark = theme.mode == ThemeMode::Dark;
        let palette = Palette::current(cx);
        let colors_loaded = PluginRegistry::is_installed::<ColorsPlugin>(cx);
        let active_swatch = Shared::<ShowcaseStore>::global(cx)
            .map(|s| s.read(cx).selected_swatch_color)
            .unwrap_or(palette.blue.s500);

        let plugin_badge = row()
            .align_center()
            .gap(8)
            .padding_x(10)
            .padding_y(6)
            .rounded(8)
            .background(c.surface)
            .border(1, c.border)
            .child(
                container()
                    .width(10)
                    .height(10)
                    .rounded(5)
                    .background(active_swatch),
            )
            .child(
                text(if colors_loaded {
                    "seedx-colors: active"
                } else {
                    "seedx-colors: missing"
                })
                .size(12)
                .muted(),
            );

        if self.compact {
            return column()
                .fill_width()
                .padding(12)
                .gap(10)
                .background(c.sidebar)
                .raw(move |d| d.border_b_1().border_color(c.border.to_gpui()))
                .child(
                    row()
                        .fill_width()
                        .wrap()
                        .justify_between()
                        .align_center()
                        .gap(10)
                        .child(
                            row()
                                .align_center()
                                .gap(10)
                                .child(app_icon(DEMO_PNG).size(26).rounded(6))
                                .child(text("Seedx UI").size(15).bold())
                                .child(plugin_badge),
                        )
                        .child(
                            row()
                                .wrap()
                                .gap(8)
                                .child(
                                    button(if is_dark { "Light" } else { "Black" })
                                        .id("compact-theme-btn")
                                        .icon(SUN_SVG)
                                        .secondary()
                                        .background(c.accent_soft)
                                        .bordered(1, c.border)
                                        .on_raw_click(move |_, _, cx| {
                                            let next = if Theme::current(cx).mode == ThemeMode::Dark
                                            {
                                                Theme::light()
                                            } else {
                                                black_white10_theme(Palette::current(cx), None)
                                            };
                                            cx.set_global(next);
                                            cx.refresh_windows();
                                        }),
                                )
                                .child(
                                    button("Docs")
                                        .id("compact-docs-btn")
                                        .icon(BOOK_SVG)
                                        .primary()
                                        .bordered(1, c.border)
                                        .on_raw_click(|_, _, cx| {
                                            docs_service::open_docs_url(GITHUB_DOCS_URL, cx);
                                        }),
                                ),
                        ),
                )
                .child(
                    scroll_view("compact-nav")
                        .horizontal()
                        .fill_width()
                        .gap(6)
                        .children(Section::ALL.into_iter().map(|sec| {
                            let is_active = sec == self.active;
                            button(sec.label())
                                .id(SharedString::from(format!("compact-{}", sec.label())))
                                .ghost()
                                .active(is_active)
                                .when(!is_active, |b| b.bordered(1, c.border))
                                .flex_shrink_0()
                                .on_raw_click(move |_, _, cx| {
                                    Router::go(sec, cx);
                                })
                        })),
                )
                .into_any_element();
        }

        column()
            .width(250)
            .fill_height()
            .raw(|d| d.flex_shrink_0())
            .padding(16)
            .gap(12)
            .background(c.sidebar)
            .raw(move |d| d.border_r_1().border_color(c.border.to_gpui()))
            .child(
                row()
                    .align_center()
                    .gap(10)
                    .padding_y(4)
                    .child(app_icon(DEMO_PNG).size(30).rounded(8))
                    .child(
                        column()
                            .gap(2)
                            .child(text("Seedx UI").size(16).bold())
                            .child(text("Architecture & Showcase").size(12).muted()),
                    ),
            )
            .child(plugin_badge)
            .child(divider())
            .child(
                scroll_view("sidebar-nav-scroll")
                    .vertical()
                    .fill_width()
                    .raw(|s| s.flex_1())
                    .gap(4)
                    .children(Section::ALL.into_iter().map(|sec| {
                        let is_active = sec == self.active;
                        button(sec.label())
                            .id(sec.label())
                            .ghost()
                            .active(is_active)
                            .full_width()
                            .when(!is_active, |b| b.bordered(1, Color::TRANSPARENT))
                            .on_raw_click(move |_, _, cx| {
                                Router::go(sec, cx);
                            })
                    })),
            )
            .child(divider())
            .child(
                column()
                    .gap(8)
                    .child(
                        button(if is_dark {
                            "Switch to Light"
                        } else {
                            "Black + White/10"
                        })
                        .icon(SUN_SVG)
                        .secondary()
                        .full_width()
                        .background(c.accent_soft)
                        .bordered(1, c.border)
                        .on_raw_click(move |_, _, cx| {
                            let next = if Theme::current(cx).mode == ThemeMode::Dark {
                                Theme::light()
                            } else {
                                black_white10_theme(Palette::current(cx), None)
                            };
                            cx.set_global(next);
                            cx.refresh_windows();
                        }),
                    )
                    .child(
                        button("Docs on GitHub")
                            .id("sidebar-docs-btn")
                            .icon(BOOK_SVG)
                            .primary()
                            .full_width()
                            .bordered(1, c.border)
                            .on_raw_click(|_, _, cx| {
                                docs_service::open_docs_url(GITHUB_DOCS_URL, cx);
                            }),
                    )
                    .child(
                        button("GitHub Repository")
                            .id("sidebar-repo-btn")
                            .icon(EXTERNAL_SVG)
                            .secondary()
                            .full_width()
                            .background(c.accent_soft)
                            .bordered(1, c.border)
                            .on_raw_click(|_, _, cx| {
                                docs_service::open_docs_url(GITHUB_REPO_URL, cx);
                            }),
                    ),
            )
            .into_any_element()
    }
}

seedx::into_element!(Sidebar);
