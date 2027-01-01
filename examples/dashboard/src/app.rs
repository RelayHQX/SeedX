use crate::layouts::DashboardLayout;
use crate::state::AppSession;
use seedx::prelude::*;

pub fn run() {
    let config = SeedxConfig::from_file("examples/dashboard/Seedx.toml")
        .unwrap_or_else(|_| SeedxConfig::load_or_default());

    App::new()
        .config(config)
        .setup(|cx| {
            Shared::global_init(
                AppSession {
                    username: "spidey".to_string(),
                },
                cx,
            );
        })
        .root(DashboardLayout::new)
        .run();
}
