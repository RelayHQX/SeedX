use crate::layouts::AppShell;
use crate::state::ShowcaseStore;
use crate::theme::ShowcaseThemePlugin;
use crate::theme::assets::DEMO_PNG;
use seedx::prelude::*;
use seedx_colors::ColorsPlugin;

pub fn run() {
    let config = SeedxConfig::from_file("examples/showcase/Seedx.toml")
        .unwrap_or_else(|_| SeedxConfig::load_or_default());

    App::new()
        .config(config)
        .icon_png(DEMO_PNG)
        .plugins((ColorsPlugin::new(), ShowcaseThemePlugin))
        .setup(|cx| {
            Shared::global_init(ShowcaseStore::default(), cx);
        })
        .root(AppShell::new)
        .run();
}
