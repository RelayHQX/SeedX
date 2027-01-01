use crate::config::SeedxConfig;
#[cfg(feature = "window-icon")]
use crate::config::decode_window_icon;
use crate::plugin::{
    AppConfigureHook, Plugin, PluginHost, Plugins, ReadyHook, SetupHook, WindowOptionsHook,
};
use crate::view::{View, ViewContext, ViewHost};
use gpui::{
    AppContext as _, AssetSource, Context, QuitMode, TaskExt as _, Window, WindowOptions,
    http_client::HttpClient,
};
use gpui_platform::application;
use seedx_theme::Theme;
#[cfg(feature = "window-icon")]
use std::sync::Arc;

type OpenWindowFn = Box<dyn FnOnce(WindowOptions, &mut gpui::App)>;

/// Top-level Seedx application builder wrapping GPUI's platform lifecycle.
pub struct App {
    config: SeedxConfig,
    theme: Option<Theme>,
    #[cfg(feature = "window-icon")]
    icon: Option<Arc<image::RgbaImage>>,
    quit_mode: QuitMode,
    plugins: PluginHost,
    app_configure_hooks: Vec<AppConfigureHook>,
    setup_hooks: Vec<SetupHook>,
    window_options_hooks: Vec<WindowOptionsHook>,
    ready_hooks: Vec<ReadyHook>,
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
            plugins: PluginHost::new(),
            app_configure_hooks: Vec::new(),
            setup_hooks: Vec::new(),
            window_options_hooks: Vec::new(),
            ready_hooks: Vec::new(),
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

    /// Registers a GPUI `AssetSource` for loading `img(...)` and `svg()` assets.
    pub fn assets<A: AssetSource>(mut self, assets: A) -> Self {
        self.app_configure_hooks
            .push(Box::new(move |app| app.with_assets(assets)));
        self
    }

    /// Registers a GPUI `HttpClient` for loading remote `img(...)` URLs.
    pub fn http_client(mut self, client: std::sync::Arc<dyn HttpClient>) -> Self {
        self.app_configure_hooks
            .push(Box::new(move |app| app.with_http_client(client)));
        self
    }

    /// Customizes GPUI's `Application` builder directly before launching the event loop.
    pub fn application(
        mut self,
        hook: impl FnOnce(gpui::Application) -> gpui::Application + 'static,
    ) -> Self {
        self.app_configure_hooks.push(Box::new(hook));
        self
    }

    /// Registers a [`Plugin`] on top of GPUI's setup lifecycle.
    pub fn plugin<P: Plugin>(mut self, plugin: P) -> Self {
        self.plugins.add(plugin, &mut self.config, &mut self.theme);
        self
    }

    /// Registers a [`Plugins`] bundle or tuple of plugins.
    pub fn plugins<B: Plugins>(mut self, plugins: B) -> Self {
        self.plugins
            .add_bundle(plugins, &mut self.config, &mut self.theme);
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
        self.window_options_hooks.push(Box::new(hook));
        self
    }

    /// Registers a callback executed after the primary window has been opened.
    pub fn on_ready(mut self, hook: impl FnOnce(&mut gpui::App) + 'static) -> Self {
        self.ready_hooks.push(Box::new(hook));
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
        let mut plugins = self.plugins;
        let app_configure_hooks = self.app_configure_hooks;
        let setup_hooks = self.setup_hooks;
        let window_options_hooks = self.window_options_hooks;
        let ready_hooks = self.ready_hooks;
        let open_window = self.open_window;
        #[cfg(feature = "window-icon")]
        let app_icon = self.icon;

        let mut gpui_app = application().with_quit_mode(self.quit_mode);
        gpui_app = plugins.apply_app_config(gpui_app);
        for hook in app_configure_hooks {
            gpui_app = hook(gpui_app);
        }

        gpui_app.run(move |cx| {
            cx.set_global(theme);
            cx.set_global(GlobalSeedxConfig(config.clone()));
            cx.set_global(plugins.registry.clone());

            plugins.run_setup(cx);

            for hook in setup_hooks {
                hook(cx);
            }

            #[allow(unused_mut)]
            let mut options = config.to_window_options(cx);
            #[cfg(feature = "window-icon")]
            if let Some(icon) = app_icon {
                options.icon = Some(icon);
            }
            options = plugins.apply_window_options(options, cx);
            for hook in window_options_hooks {
                options = hook(options, cx);
            }

            if let Some(open) = open_window {
                open(options, cx);
            }

            plugins.run_ready(cx);
            for hook in ready_hooks {
                hook(cx);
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
