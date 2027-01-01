use crate::config::SeedxConfig;
use gpui::{
    App as GpuiApp, Application as GpuiApplication, AssetSource, Global, WindowOptions,
    http_client::HttpClient,
};
use seedx_theme::Theme;
use std::any::TypeId;
use std::collections::HashSet;
use std::sync::Arc;

pub(crate) type AppConfigureHook = Box<dyn FnOnce(GpuiApplication) -> GpuiApplication>;
pub(crate) type SetupHook = Box<dyn FnOnce(&mut GpuiApp)>;
pub(crate) type WindowOptionsHook = Box<dyn FnOnce(WindowOptions, &GpuiApp) -> WindowOptions>;
pub(crate) type ReadyHook = Box<dyn FnOnce(&mut GpuiApp)>;

/// Extends a Seedx [`App`](crate::App) with reusable GPUI setup, globals,
/// keybindings, window customization, and post-launch hooks.
///
/// Plugins sit directly on top of GPUI's `App` lifecycle without hiding it:
/// - [`Plugin::build`] runs before GPUI launches to register dependency plugins,
///   inspect or adjust [`SeedxConfig`], set a default [`Theme`], or push
///   `WindowOptions` / `on_ready` hooks.
/// - [`Plugin::setup`] runs inside GPUI's `application().run(|cx| ...)` callback
///   with `&mut gpui::App` to install globals, `Shared<T>`, actions, and keybindings.
/// - [`Plugin::ready`] runs once after the primary window is opened.
pub trait Plugin: 'static {
    /// Human-readable plugin identifier (defaults to `std::any::type_name::<Self>()`).
    fn name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }

    /// Whether registering the same plugin type more than once should be ignored.
    ///
    /// Defaults to `true` so shared dependency plugins (for example `ColorsPlugin`)
    /// are safely deduplicated when multiple plugins require them.
    fn unique(&self) -> bool {
        true
    }

    /// Configures the Seedx application builder before GPUI starts.
    fn build(&mut self, app: &mut PluginContext<'_>) {
        let _ = app;
    }

    /// Initializes GPUI state (globals, `Shared<T>`, keybindings, actions, tasks)
    /// during startup.
    fn setup(&mut self, cx: &mut GpuiApp) {
        let _ = cx;
    }

    /// Runs once after the main application window is opened.
    fn ready(&mut self, cx: &mut GpuiApp) {
        let _ = cx;
    }
}

/// Collection or bundle of plugins that can be registered together via [`App::plugins`](crate::App::plugins).
pub trait Plugins {
    fn register(self, app: &mut PluginContext<'_>);
}

impl<P: Plugin> Plugins for P {
    fn register(self, app: &mut PluginContext<'_>) {
        app.plugin(self);
    }
}

macro_rules! impl_plugins_tuple {
    ($($name:ident : $idx:tt),+ $(,)?) => {
        impl<$($name: Plugins),+> Plugins for ($($name,)+) {
            fn register(self, app: &mut PluginContext<'_>) {
                $(self.$idx.register(app);)+
            }
        }
    };
}

impl_plugins_tuple!(A: 0);
impl_plugins_tuple!(A: 0, B: 1);
impl_plugins_tuple!(A: 0, B: 1, C: 2);
impl_plugins_tuple!(A: 0, B: 1, C: 2, D: 3);
impl_plugins_tuple!(A: 0, B: 1, C: 2, D: 3, E: 4);
impl_plugins_tuple!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5);
impl_plugins_tuple!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6);
impl_plugins_tuple!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7);

/// Runtime registry of installed plugins, stored as a GPUI `Global`.
#[derive(Clone, Debug, Default)]
pub struct PluginRegistry {
    names: Vec<&'static str>,
    type_ids: HashSet<TypeId>,
}

impl Global for PluginRegistry {}

impl PluginRegistry {
    /// Returns the active [`PluginRegistry`] from GPUI globals.
    pub fn current(cx: &GpuiApp) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_default()
    }

    /// Returns `true` if plugin `P` is installed in this registry.
    pub fn has<P: Plugin>(&self) -> bool {
        self.type_ids.contains(&TypeId::of::<P>())
    }

    /// Convenience helper checking whether plugin `P` is installed in `cx`.
    pub fn is_installed<P: Plugin>(cx: &GpuiApp) -> bool {
        cx.try_global::<Self>()
            .is_some_and(|registry| registry.has::<P>())
    }

    /// Returns the registered plugin names in initialization order.
    pub fn names(&self) -> &[&'static str] {
        &self.names
    }
}

pub(crate) enum PluginSetupStep {
    Plugin(usize),
    Hook(SetupHook),
}

pub(crate) struct PluginHost {
    pub(crate) plugins: Vec<Box<dyn Plugin>>,
    pub(crate) registry: PluginRegistry,
    pub(crate) app_configure_hooks: Vec<AppConfigureHook>,
    pub(crate) setup_steps: Vec<PluginSetupStep>,
    pub(crate) window_options_hooks: Vec<WindowOptionsHook>,
    pub(crate) ready_hooks: Vec<ReadyHook>,
}

impl Default for PluginHost {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginHost {
    pub(crate) fn new() -> Self {
        Self {
            plugins: Vec::new(),
            registry: PluginRegistry::default(),
            app_configure_hooks: Vec::new(),
            setup_steps: Vec::new(),
            window_options_hooks: Vec::new(),
            ready_hooks: Vec::new(),
        }
    }

    pub(crate) fn apply_app_config(&mut self, mut app: GpuiApplication) -> GpuiApplication {
        for hook in std::mem::take(&mut self.app_configure_hooks) {
            app = hook(app);
        }
        app
    }

    pub(crate) fn has<P: Plugin>(&self) -> bool {
        self.registry.has::<P>()
    }

    pub(crate) fn add<P: Plugin>(
        &mut self,
        plugin: P,
        config: &mut SeedxConfig,
        theme: &mut Option<Theme>,
    ) {
        let type_id = TypeId::of::<P>();
        if plugin.unique() && self.registry.type_ids.contains(&type_id) {
            return;
        }

        let name = plugin.name();
        self.registry.type_ids.insert(type_id);

        let mut boxed: Box<dyn Plugin> = Box::new(plugin);
        let mut local_setup_hooks = Vec::new();
        {
            let mut ctx = PluginContext {
                host: self,
                config,
                theme,
                local_setup_hooks: &mut local_setup_hooks,
            };
            boxed.build(&mut ctx);
        }

        let idx = self.plugins.len();
        self.plugins.push(boxed);
        self.registry.names.push(name);
        self.setup_steps.push(PluginSetupStep::Plugin(idx));
        for hook in local_setup_hooks {
            self.setup_steps.push(PluginSetupStep::Hook(hook));
        }
    }

    pub(crate) fn add_bundle<B: Plugins>(
        &mut self,
        bundle: B,
        config: &mut SeedxConfig,
        theme: &mut Option<Theme>,
    ) {
        let mut local_setup_hooks = Vec::new();
        {
            let mut ctx = PluginContext {
                host: self,
                config,
                theme,
                local_setup_hooks: &mut local_setup_hooks,
            };
            bundle.register(&mut ctx);
        }
        for hook in local_setup_hooks {
            self.setup_steps.push(PluginSetupStep::Hook(hook));
        }
    }

    pub(crate) fn run_setup(&mut self, cx: &mut GpuiApp) {
        let steps = std::mem::take(&mut self.setup_steps);
        for step in steps {
            match step {
                PluginSetupStep::Plugin(idx) => {
                    if let Some(plugin) = self.plugins.get_mut(idx) {
                        plugin.setup(cx);
                    }
                }
                PluginSetupStep::Hook(hook) => hook(cx),
            }
        }
    }

    pub(crate) fn apply_window_options(
        &mut self,
        mut options: WindowOptions,
        cx: &GpuiApp,
    ) -> WindowOptions {
        for hook in std::mem::take(&mut self.window_options_hooks) {
            options = hook(options, cx);
        }
        options
    }

    pub(crate) fn run_ready(&mut self, cx: &mut GpuiApp) {
        for plugin in &mut self.plugins {
            plugin.ready(cx);
        }
        for hook in std::mem::take(&mut self.ready_hooks) {
            hook(cx);
        }
    }
}

/// Builder context passed into [`Plugin::build`] and [`Plugins::register`].
pub struct PluginContext<'a> {
    host: &'a mut PluginHost,
    config: &'a mut SeedxConfig,
    theme: &'a mut Option<Theme>,
    local_setup_hooks: &'a mut Vec<SetupHook>,
}

impl PluginContext<'_> {
    /// Installs a dependency or child plugin before this plugin finishes building.
    pub fn plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        self.host.add(plugin, self.config, self.theme);
        self
    }

    /// Installs a [`Plugins`] bundle or tuple of plugins.
    pub fn plugins<B: Plugins>(&mut self, plugins: B) -> &mut Self {
        self.host.add_bundle(plugins, self.config, self.theme);
        self
    }

    /// Returns `true` if plugin `P` has already been registered.
    pub fn has_plugin<P: Plugin>(&self) -> bool {
        self.host.has::<P>()
    }

    /// Borrows the current [`SeedxConfig`].
    pub fn config(&self) -> &SeedxConfig {
        self.config
    }

    /// Mutably borrows the current [`SeedxConfig`].
    pub fn config_mut(&mut self) -> &mut SeedxConfig {
        self.config
    }

    /// Returns the explicit [`Theme`] override if one has been set.
    pub fn theme(&self) -> Option<&Theme> {
        self.theme.as_ref()
    }

    /// Sets the application [`Theme`], overriding any earlier theme setting.
    pub fn set_theme(&mut self, theme: Theme) -> &mut Self {
        *self.theme = Some(theme);
        self
    }

    /// Sets the application [`Theme`] only if no explicit theme has been chosen yet.
    pub fn set_default_theme(&mut self, theme: Theme) -> &mut Self {
        if self.theme.is_none() {
            *self.theme = Some(theme);
        }
        self
    }

    /// Registers an additional GPUI `App` setup hook for this plugin.
    pub fn setup(&mut self, hook: impl FnOnce(&mut GpuiApp) + 'static) -> &mut Self {
        self.local_setup_hooks.push(Box::new(hook));
        self
    }

    /// Configures GPUI's `Application` builder before `run` (e.g. `with_assets`, `with_http_client`).
    pub fn application(
        &mut self,
        hook: impl FnOnce(GpuiApplication) -> GpuiApplication + 'static,
    ) -> &mut Self {
        self.host.app_configure_hooks.push(Box::new(hook));
        self
    }

    /// Registers a GPUI `AssetSource` for loading `img(...)` and `svg()` assets.
    pub fn assets<A: AssetSource>(&mut self, assets: A) -> &mut Self {
        self.application(move |app| app.with_assets(assets))
    }

    /// Registers a GPUI `HttpClient` for loading remote `img(...)` URLs.
    pub fn http_client(&mut self, client: Arc<dyn HttpClient>) -> &mut Self {
        self.application(move |app| app.with_http_client(client))
    }

    /// Registers a GPUI `WindowOptions` customization hook.
    pub fn window_options(
        &mut self,
        hook: impl FnOnce(WindowOptions, &GpuiApp) -> WindowOptions + 'static,
    ) -> &mut Self {
        self.host.window_options_hooks.push(Box::new(hook));
        self
    }

    /// Registers a callback that runs after the primary window opens.
    pub fn on_ready(&mut self, hook: impl FnOnce(&mut GpuiApp) + 'static) -> &mut Self {
        self.host.ready_hooks.push(Box::new(hook));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct DepPlugin(Rc<RefCell<Vec<&'static str>>>);

    impl Plugin for DepPlugin {
        fn name(&self) -> &'static str {
            "dep"
        }

        fn build(&mut self, app: &mut PluginContext<'_>) {
            self.0.borrow_mut().push("dep:build");
            let log = Rc::clone(&self.0);
            app.setup(move |_| log.borrow_mut().push("dep:hook"));
        }

        fn setup(&mut self, _cx: &mut GpuiApp) {
            self.0.borrow_mut().push("dep:setup");
        }
    }

    struct MainPlugin(Rc<RefCell<Vec<&'static str>>>);

    impl Plugin for MainPlugin {
        fn name(&self) -> &'static str {
            "main"
        }

        fn build(&mut self, app: &mut PluginContext<'_>) {
            self.0.borrow_mut().push("main:build:start");
            app.plugin(DepPlugin(Rc::clone(&self.0)));
            let log = Rc::clone(&self.0);
            app.setup(move |_| log.borrow_mut().push("main:hook"));
            app.set_default_theme(Theme::light());
            self.0.borrow_mut().push("main:build:end");
        }

        fn setup(&mut self, _cx: &mut GpuiApp) {
            self.0.borrow_mut().push("main:setup");
        }
    }

    struct RepeatablePlugin;

    impl Plugin for RepeatablePlugin {
        fn name(&self) -> &'static str {
            "repeatable"
        }

        fn unique(&self) -> bool {
            false
        }
    }

    #[test]
    fn deduplicates_unique_plugins_and_allows_non_unique() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut host = PluginHost::new();
        let mut config = SeedxConfig::default();
        let mut theme = None;

        host.add(DepPlugin(Rc::clone(&log)), &mut config, &mut theme);
        host.add(MainPlugin(Rc::clone(&log)), &mut config, &mut theme);
        host.add(RepeatablePlugin, &mut config, &mut theme);
        host.add(RepeatablePlugin, &mut config, &mut theme);

        assert!(host.has::<DepPlugin>());
        assert!(host.has::<MainPlugin>());
        assert_eq!(
            host.registry.names(),
            &["dep", "main", "repeatable", "repeatable"]
        );
        assert_eq!(theme.expect("default theme set").mode, seedx_theme::ThemeMode::Light);

        // `DepPlugin` was already added before `MainPlugin`, so `dep:build` only runs once.
        assert_eq!(
            *log.borrow(),
            vec!["dep:build", "main:build:start", "main:build:end"]
        );
    }

    #[test]
    fn plugin_bundle_registers_tuples() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut host = PluginHost::new();
        let mut config = SeedxConfig::default();
        let mut theme = Some(Theme::dark());

        host.add_bundle(
            (MainPlugin(Rc::clone(&log)), RepeatablePlugin),
            &mut config,
            &mut theme,
        );

        // Dependency `dep` is registered before `main`, then `repeatable`.
        assert_eq!(host.registry.names(), &["dep", "main", "repeatable"]);
        // Explicit user theme is preserved when `set_default_theme` is called.
        assert_eq!(theme.unwrap().mode, seedx_theme::ThemeMode::Dark);
    }
}
