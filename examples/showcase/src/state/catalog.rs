use super::route::Section;

pub const GITHUB_REPO_URL: &str = "https://github.com/RelayHQX/seedx";
pub const GITHUB_DOCS_URL: &str = "https://github.com/RelayHQX/seedx/tree/main/docs";

pub struct PropSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub description: &'static str,
}

pub fn props_for(section: Section) -> &'static [PropSpec] {
    match section {
        Section::Layout => &[
            PropSpec {
                name: "column() / row() / container()",
                signature: "Column / Row / Container",
                description: "Flex col, flex row, and box wrappers over GPUI Div (implement Element + InteractiveElement)",
            },
            PropSpec {
                name: "spacer() / space(v)",
                signature: "-> Div",
                description: "Flexible flex_1() spacer or fixed-size empty spacing box",
            },
            PropSpec {
                name: ".gap(v) / .spacing(v)",
                signature: "impl IntoPx",
                description: "Sets row and column gap in pixels (.spacing works on any GPUI Styled element)",
            },
            PropSpec {
                name: ".padding(v) / .padding_x / .padding_y",
                signature: "impl IntoPx",
                description: "Uniform, horizontal, or vertical padding in pixels",
            },
            PropSpec {
                name: ".margin(v) / .margin_x / .margin_y",
                signature: "impl IntoPx",
                description: "Uniform, horizontal, or vertical margin in pixels via SeedxStyled",
            },
            PropSpec {
                name: ".fill() / .width(v) / .height(v)",
                signature: "impl IntoPx",
                description: "Expands to size_full() or sets fixed/min/max pixel dimensions",
            },
            PropSpec {
                name: ".center() / .align_center() / .justify_between()",
                signature: "self -> Self",
                description: "Centers on both axes, centers cross-axis, or spaces children apart",
            },
            PropSpec {
                name: ".background(c) / .rounded(r) / .border(w, c)",
                signature: "Color, IntoPx",
                description: "Background color, corner radius, and border (.radius / .bordered on all Styled)",
            },
            PropSpec {
                name: ".id(id) / .track_focus(&h) / .raw(f)",
                signature: "InteractiveElement",
                description: "Enables Stateful scrolling/clicks/key events directly or unwraps to Div",
            },
        ],
        Section::TextAndBadges => &[
            PropSpec {
                name: "text(content)",
                signature: "impl IntoText -> Text",
                description: "Accepts &str, String, SharedString, numbers, bool, and State<T>",
            },
            PropSpec {
                name: ".size(v)",
                signature: "impl IntoPx",
                description: "Font size in pixels (defaults to GPUI text_sm)",
            },
            PropSpec {
                name: ".color(c) / .muted()",
                signature: "impl Into<Color>",
                description: "Explicit text color or theme.colors.text_muted",
            },
            PropSpec {
                name: ".bold() / .semibold() / .medium()",
                signature: "self -> Self",
                description: "Applies FontWeight::BOLD, SEMIBOLD, or MEDIUM",
            },
            PropSpec {
                name: "badge(label)",
                signature: "impl Into<SharedString>",
                description: "Pill-shaped status tag styled with accent_soft and border",
            },
            PropSpec {
                name: "divider() / .vertical()",
                signature: "Divider",
                description: "1px horizontal separator or 1px vertical separator",
            },
        ],
        Section::ButtonsAndIcons => &[
            PropSpec {
                name: "button(label)",
                signature: "impl Into<SharedString>",
                description: "Creates a Primary button with ElementId derived from label",
            },
            PropSpec {
                name: ".id(id)",
                signature: "impl Into<ElementId>",
                description: "Explicit ElementId when multiple buttons share the same label",
            },
            PropSpec {
                name: ".primary() / .secondary() / .ghost() / .danger()",
                signature: "ButtonVariant",
                description: "Switches visual variant or pass .variant(ButtonVariant::...)",
            },
            PropSpec {
                name: ".active(b) / .full_width()",
                signature: "bool",
                description: "Highlights Ghost buttons (for sidebar nav) or sets w_full()",
            },
            PropSpec {
                name: ".icon(svg_bytes)",
                signature: "&'static [u8]",
                description: "Renders an embedded SVG icon before the button label",
            },
            PropSpec {
                name: ".on_click(cx, f) / .on_click_event / .on_raw_click",
                signature: "Listener",
                description: "ViewContext click handler with auto-notify or raw GPUI click closure",
            },
            PropSpec {
                name: "icon(svg) / icon_path(path)",
                signature: ".size(v), .color(c), .muted()",
                description: "Vector SVG icon tinted automatically by active Theme",
            },
            PropSpec {
                name: "app_icon(png_bytes)",
                signature: ".size(v), .rounded(r)",
                description: "Embedded PNG raster icon rendered natively with GPUI img()",
            },
        ],
        Section::InputAndFocus => &[
            PropSpec {
                name: "InputState::new(s)",
                signature: ".get(), .set(s), .clear(), .state()",
                description: "Cloneable reactive input state backed by State<String>",
            },
            PropSpec {
                name: "InputState focus helpers",
                signature: ".focus_handle(cx), .focus(w, cx), .is_focused(w)",
                description: "Direct interoperability with GPUI's FocusHandle",
            },
            PropSpec {
                name: "input(id, &state, cx)",
                signature: "ElementId, &InputState, &ViewContext",
                description: "Interactive single-line text field bound to InputState",
            },
            PropSpec {
                name: ".placeholder(s) / .masked(b)",
                signature: "SharedString, bool",
                description: "Empty placeholder text and password bullet masking",
            },
            PropSpec {
                name: ".on_change(f) / .on_submit(f)",
                signature: "Fn(&str, &mut App)",
                description: "Fires on text edits or when Enter is pressed while focused",
            },
            PropSpec {
                name: "Styled + SeedxStyled",
                signature: ".width(v), .radius(r), .bordered(w, c)",
                description: "Input implements gpui::Styled so all Seedx & GPUI styles apply",
            },
        ],
        Section::MediaAndScroll => &[
            PropSpec {
                name: "scroll_view(id)",
                signature: "impl Into<ElementId> -> ScrollView",
                description: "Scrollable container with visible active scrollbars & nested scroll isolation by default",
            },
            PropSpec {
                name: ".direction(dir)",
                signature: "ScrollDirection::Vertical | Horizontal | Both",
                description: "Sets scroll overflow axis and updates inner non-shrinking content layout",
            },
            PropSpec {
                name: ".vertical() / .horizontal() / .both()",
                signature: "self -> Self",
                description: "Ergonomic direction shorthands over ScrollDirection",
            },
            PropSpec {
                name: ".handle(&h) / .track_scroll(&h)",
                signature: "&ScrollHandle",
                description: "Binds an external GPUI ScrollHandle (otherwise persisted automatically)",
            },
            PropSpec {
                name: ".hide_scrollbars() / .propagate_scroll()",
                signature: "self -> Self",
                description: "Opt out of default visible scrollbar track/thumb or nested scroll isolation",
            },
            PropSpec {
                name: ".restrict_to_axis()",
                signature: "self -> Self",
                description: "Locks touchpad scroll gestures to the dominant axis",
            },
            PropSpec {
                name: "container()",
                signature: ".padding(v), .rounded(r), .border(w, c)",
                description: "Builds themed surface boxes directly without a separate Card type",
            },
            PropSpec {
                name: "img(source)",
                signature: "impl Into<ImageSource>",
                description: "Native GPUI image from URL, path, AssetSource, Arc<Image>, or RenderImage",
            },
            PropSpec {
                name: ".object_fit(fit) / .grayscale(b)",
                signature: "ObjectFit, bool",
                description: "Controls image aspect scaling and grayscale rendering (StyledImage)",
            },
            PropSpec {
                name: "image_cache(retain_all(id))",
                signature: "ElementId",
                description: "Retains decoded images across frames for lists and galleries",
            },
        ],
        Section::GpuiElements => &[
            PropSpec {
                name: "svg()",
                signature: ".path(p) / .data(bytes)",
                description: "Native GPUI vector SVG element with SeedxStyled sizing",
            },
            PropSpec {
                name: "canvas(prepaint, paint)",
                signature: "Bounds<Pixels>, Window, App",
                description: "Immediate-mode custom GPUI painting (quads, paths, charts)",
            },
            PropSpec {
                name: "uniform_list(id, count, f)",
                signature: "Range<usize>, Window, App",
                description: "Virtualized fixed-height scrolling list for thousands of items",
            },
            PropSpec {
                name: "list(state, render_item)",
                signature: "ListState",
                description: "Virtualized variable-height scrolling list",
            },
            PropSpec {
                name: "container_query(render)",
                signature: "Size<Pixels>, Window, App",
                description: "Responds dynamically to parent-assigned pixel dimensions",
            },
            PropSpec {
                name: "anchored() + deferred(child)",
                signature: ".anchor(...), .with_priority(n)",
                description: "Window-bounded popovers and z-ordered deferred overlay rendering",
            },
            PropSpec {
                name: "surface(buf) & Priority::RealtimeAudio",
                signature: "Surface / BackgroundExecutor",
                description: "CoreVideo surface on Apple targets; realtime thread priority for audio DSP",
            },
        ],
        Section::ColorsAndPlugins => &[
            PropSpec {
                name: "App::new().plugin(p)",
                signature: "impl Plugin",
                description: "Registers a plugin on top of GPUI setup (deduplicated by TypeId)",
            },
            PropSpec {
                name: "App::new().plugins((a, b))",
                signature: "impl Plugins",
                description: "Registers a tuple or custom Plugins bundle",
            },
            PropSpec {
                name: "Plugin::build / setup / ready",
                signature: "PluginContext / &mut gpui::App",
                description: "Pre-launch config/WindowOptions, GPUI globals/actions, and post-window hooks",
            },
            PropSpec {
                name: "PluginRegistry",
                signature: "::is_installed::<P>(cx) / .names()",
                description: "GPUI global tracking all registered plugins at runtime",
            },
            PropSpec {
                name: "ColorsPlugin (seedx-colors)",
                signature: "::new().customize(|p| ...)",
                description: "External plugin crate installing Tailwind-inspired Palette as a Global",
            },
            PropSpec {
                name: "cx.palette() / Palette::get",
                signature: "ColorsExt / (name, shade)",
                description: "Reads 22 color families x 11 shades (50..=950) anywhere in views",
            },
        ],
    }
}
