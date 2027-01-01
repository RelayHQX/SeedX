use crate::config::SeedxConfig;
#[cfg(feature = "window-icon")]
use crate::config::decode_window_icon;
use crate::view::{View, ViewContext, ViewHost};
use gpui::{AppContext as _, Context, QuitMode, TaskExt as _, Window, WindowOptions};
use gpui_platform::application;
use seedx_theme::Theme;
#[cfg(feature = "window-icon")]
use std::sync::Arc;

type SetupFn = Box<dyn FnOnce(&mut gpui::App)>;
type WindowOptionsHook = Box<dyn FnOnce(WindowOptions, &gpui::App) -> WindowOptions>;
type OpenWindowFn = Box<dyn FnOnce(WindowOptions, &mut gpui::App)>;

/// Top-level Seedx application builder wrapping GPUI's platform lifecycle.
pub struct App {
    config: SeedxConfig,
    theme: Option<Theme>,
    #[cfg(feature = "window-icon")]
    icon: Option<Arc<image::RgbaImage>>,
    quit_mode: QuitMode,
    setup_hooks: Vec<SetupFn>,
    window_options_hook: Option<WindowOptionsHook>,
    open_window: Option<OpenWindowFn>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// Creates a new Seedx application, loading `Seedx.toml` if `config` feature is enabled.
    pub fn new() -> Self {
        Self {
            config: SeedxConfig::load_or_default(),
            theme: None,
            #[cfg(feature = "window-icon")]
            icon: None,
            quit_mode: QuitMode::LastWindowClosed,
            setup_hooks: Vec::new(),
            window_options_hook: None,
            open_window: None,
        }
    }

    /// Overrides the loaded `SeedxConfig`.
    pub fn config(mut self, config: SeedxConfig) -> Self {
        self.config = config;
        self
    }

    /// Sets the primary window title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.config.window.title = title.into();
        self
    }

    /// Sets the initial window size in pixels.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.config.window.width = width;
        self.config.window.height = height;
        self
    }

    /// Sets the active theme (overrides `[ui] theme` from `Seedx.toml`).
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Sets the OS window icon from embedded PNG bytes (requires `window-icon` feature).
    #[cfg(feature = "window-icon")]
    pub fn icon_png(mut self, png_bytes: &[u8]) -> Self {
        self.icon = decode_window_icon(png_bytes);
        self
    }

    /// Sets the OS window icon from a PNG file path on disk (requires `window-icon` feature).
    #[cfg(feature = "window-icon")]
    pub fn icon_path(mut self, path: impl AsRef<std::path::Path>) -> Self {
        if let Ok(bytes) = std::fs::read(path) {
            self.icon = decode_window_icon(&bytes);
        }
        self
    }

    /// Sets GPUI's `QuitMode` (defaults to `QuitMode::LastWindowClosed`).
    pub fn quit_mode(mut self, quit_mode: QuitMode) -> Self {
        self.quit_mode = quit_mode;
        self
    }

    /// Registers a raw GPUI `App` setup hook for globals, keybindings, actions, etc.
    pub fn setup(mut self, hook: impl FnOnce(&mut gpui::App) + 'static) -> Self {
        self.setup_hooks.push(Box::new(hook));
        self
    }

    /// Customizes GPUI's native `WindowOptions` before opening the main window.
    pub fn window_options(
        mut self,
        hook: impl FnOnce(WindowOptions, &gpui::App) -> WindowOptions + 'static,
    ) -> Self {
        self.window_options_hook = Some(Box::new(hook));
        self
    }

    /// Mounts a `Default`-constructible root [`View`] as the main application window.
    pub fn window<V: View + Default>(mut self) -> Self {
        self.open_window = Some(Box::new(|options, cx| {
            cx.open_window(options, |_, cx| cx.new(|_| ViewHost::new(V::default())))
                .detach_and_log_err(cx);
        }));
        self
    }

    /// Mounts a root [`View`] constructed with access to GPUI's `Window` and `Context`.
    pub fn window_with<V: View>(
        mut self,
        build: impl FnOnce(&mut Window, &mut Context<ViewHost<V>>) -> V + 'static,
    ) -> Self {
        self.open_window = Some(Box::new(move |options, cx| {
            cx.open_window(options, move |window, cx| {
                cx.new(|cx| ViewHost::new(build(window, cx)))
            })
            .detach_and_log_err(cx);
        }));
        self
    }

    /// Mounts a root [`View`] constructed with Seedx's [`ViewContext`].
    pub fn root<V: View>(mut self, build: impl FnOnce(&mut ViewContext<V>) -> V + 'static) -> Self {
        self.open_window = Some(Box::new(move |options, cx| {
            cx.open_window(options, move |window, cx| {
                cx.new(|cx| {
                    let mut view_cx = ViewContext { window, cx };
                    ViewHost::new(build(&mut view_cx))
                })
            })
            .detach_and_log_err(cx);
        }));
        self
    }

    /// Runs the GPUI event loop.
    pub fn run(self) {
        let config = self.config;
        let theme = self.theme.unwrap_or_else(|| {
            Theme::from_name(&config.ui.theme).with_font(config.ui.font.clone())
        });
        let setup_hooks = self.setup_hooks;
        let window_options_hook = self.window_options_hook;
        let open_window = self.open_window;
        #[cfg(feature = "window-icon")]
        let app_icon = self.icon;

        application().with_quit_mode(self.quit_mode).run(move |cx| {
            cx.set_global(theme);
            cx.set_global(GlobalSeedxConfig(config.clone()));

            for hook in setup_hooks {
                hook(cx);
            }

            #[allow(unused_mut)]
            let mut options = config.to_window_options(cx);
            #[cfg(feature = "window-icon")]
            if let Some(icon) = app_icon {
                options.icon = Some(icon);
            }
            if let Some(hook) = window_options_hook {
                options = hook(options, cx);
            }

            if let Some(open) = open_window {
                open(options, cx);
            }

            cx.activate(true);
        });
    }
}

struct GlobalSeedxConfig(SeedxConfig);

impl gpui::Global for GlobalSeedxConfig {}

impl SeedxConfig {
    /// Returns the loaded `SeedxConfig` from GPUI globals.
    pub fn global(cx: &gpui::App) -> SeedxConfig {
        cx.try_global::<GlobalSeedxConfig>()
            .map(|g| g.0.clone())
            .unwrap_or_default()
    }
}
