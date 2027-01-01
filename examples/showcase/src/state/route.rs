#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Layout,
    TextAndBadges,
    ButtonsAndIcons,
    InputAndFocus,
    MediaAndScroll,
    GpuiElements,
    ColorsAndPlugins,
}

impl Section {
    pub const ALL: [Self; 7] = [
        Self::Layout,
        Self::TextAndBadges,
        Self::ButtonsAndIcons,
        Self::InputAndFocus,
        Self::MediaAndScroll,
        Self::GpuiElements,
        Self::ColorsAndPlugins,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Layout => "Layout & SeedxStyled",
            Self::TextAndBadges => "Text, Badge & Divider",
            Self::ButtonsAndIcons => "Buttons & Icons",
            Self::InputAndFocus => "Input & Focus",
            Self::MediaAndScroll => "ScrollView & Images (img)",
            Self::GpuiElements => "GPUI Native Elements",
            Self::ColorsAndPlugins => "Colors & Plugins",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Layout => "Composable flex wrappers (Column, Row, Container) and SeedxStyled across all GPUI elements.",
            Self::TextAndBadges => "Theme-aware typography, reactive State<T> text binding, status badges, and dividers.",
            Self::ButtonsAndIcons => "Button variants, active states, embedded SVG icons, and PNG app icons.",
            Self::InputAndFocus => "Reactive InputState, password masking, submit/change hooks, and GPUI FocusHandle.",
            Self::MediaAndScroll => "ScrollView with ScrollDirection (Vertical, Horizontal, Both) and GPUI native img().",
            Self::GpuiElements => "Canvas drawing, virtualized uniform_list, container_query, anchored overlays, and media.",
            Self::ColorsAndPlugins => "External seedx-colors plugin (ColorsPlugin), Theme switching, and PluginRegistry.",
        }
    }

    pub fn docs_url(self) -> &'static str {
        match self {
            Self::Layout => "https://github.com/RelayHQX/seedx/blob/main/docs/ui/layout.md",
            Self::TextAndBadges => {
                "https://github.com/RelayHQX/seedx/blob/main/docs/ui/components.md"
            }
            Self::ButtonsAndIcons => {
                "https://github.com/RelayHQX/seedx/blob/main/docs/ui/icons.md"
            }
            Self::InputAndFocus => {
                "https://github.com/RelayHQX/seedx/blob/main/docs/ui/components.md"
            }
            Self::MediaAndScroll => {
                "https://github.com/RelayHQX/seedx/blob/main/docs/ui/gpui-elements.md"
            }
            Self::GpuiElements => {
                "https://github.com/RelayHQX/seedx/blob/main/docs/ui/gpui-elements.md"
            }
            Self::ColorsAndPlugins => {
                "https://github.com/RelayHQX/seedx/blob/main/docs/core/plugins.md"
            }
        }
    }
}
