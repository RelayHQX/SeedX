use crate::components::{PropTable, SectionHeader, Sidebar, StatusFooter};
use crate::pages::{
    ButtonsPage, GpuiPage, InputPage, LayoutPage, MediaPage, PluginsPage, TextPage,
};
use crate::state::{Section, ShowcaseStore, props_for};
use seedx::prelude::*;

/// Persistent application shell mounting all route pages and observing `Router<Section>` + `Shared<ShowcaseStore>`.
pub struct AppShell {
    _route_sub: Option<Subscription>,
    _store_sub: Option<Subscription>,
    layout_page: Component<LayoutPage>,
    text_page: Component<TextPage>,
    buttons_page: Component<ButtonsPage>,
    input_page: Component<InputPage>,
    media_page: Component<MediaPage>,
    gpui_page: Component<GpuiPage>,
    plugins_page: Component<PluginsPage>,
}

impl AppShell {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        Router::init(Section::Layout, cx.cx);
        let _route_sub = Router::<Section>::observe(cx.cx);
        let _store_sub = Shared::<ShowcaseStore>::global(cx.cx).map(|s| cx.watch(&s));

        Self {
            _route_sub,
            _store_sub,
            layout_page: cx.mount(|_| LayoutPage),
            text_page: cx.mount_view(TextPage::new),
            buttons_page: cx.mount_view(ButtonsPage::new),
            input_page: cx.mount_view(InputPage::new),
            media_page: cx.mount(|_| MediaPage::default()),
            gpui_page: cx.mount(|_| GpuiPage::default()),
            plugins_page: cx.mount_view(PluginsPage::new),
        }
    }

    fn active_page(&self, section: Section) -> AnyElement {
        match section {
            Section::Layout => self.layout_page.clone().into_any_element(),
            Section::TextAndBadges => self.text_page.clone().into_any_element(),
            Section::ButtonsAndIcons => self.buttons_page.clone().into_any_element(),
            Section::InputAndFocus => self.input_page.clone().into_any_element(),
            Section::MediaAndScroll => self.media_page.clone().into_any_element(),
            Section::GpuiElements => self.gpui_page.clone().into_any_element(),
            Section::ColorsAndPlugins => self.plugins_page.clone().into_any_element(),
        }
    }
}

impl View for AppShell {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let c = cx.theme().colors;
        let section = Router::<Section>::current(cx.cx).unwrap_or(Section::Layout);
        let props = props_for(section);
        let compact = cx.viewport_size().width < px(820.0);

        let main_pane = column()
            .fill()
            .min_zero()
            .raw(|d| d.flex_1())
            .child(
                scroll_view("showcase-main-scroll")
                    .vertical()
                    .fill_width()
                    .raw(|s| s.flex_1())
                    .padding(if compact { 16 } else { 24 })
                    .gap(if compact { 16 } else { 20 })
                    .child(SectionHeader { section })
                    .child(self.active_page(section))
                    .child(PropTable { props }),
            )
            .child(StatusFooter { section });

        if compact {
            column()
                .fill()
                .min_zero()
                .background(c.bg)
                .child(Sidebar {
                    active: section,
                    compact: true,
                })
                .child(main_pane)
                .into_any_element()
        } else {
            row()
                .fill()
                .min_zero()
                .background(c.bg)
                .child(Sidebar {
                    active: section,
                    compact: false,
                })
                .child(main_pane)
                .into_any_element()
        }
    }
}
