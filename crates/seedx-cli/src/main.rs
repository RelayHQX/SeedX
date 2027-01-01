mod commands;
mod desktop;
mod features;
mod templates;

use anyhow::Result;
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help" | "help") => {
            print_help();
            Ok(())
        }
        Some("-V" | "--version" | "version") => {
            println!("seedx {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("new") => commands::cmd_new(&args[1..]),
        Some("dev") => commands::cmd_dev(&args[1..]),
        Some("build") => {
            let mut build_args = vec!["--release".to_string()];
            build_args.extend_from_slice(&args[1..]);
            commands::cmd_cargo("build", &build_args)
        }
        Some("check") => commands::cmd_cargo("check", &args[1..]),
        Some("clean") => commands::cmd_cargo("clean", &args[1..]),
        Some("add") => features::cmd_add(&args[1..]),
        Some("features") => {
            features::cmd_features();
            Ok(())
        }
        Some("generate" | "g") => {
            let kind = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("usage: seedx generate <component|page> <Name>"))?;
            let name = args
                .get(2)
                .ok_or_else(|| anyhow::anyhow!("usage: seedx generate <component|page> <Name>"))?;
            commands::cmd_generate(kind, name)
        }
        Some("install") => desktop::cmd_install_desktop(&args[1..]),
        Some("uninstall") => desktop::cmd_uninstall_desktop(&args[1..]),
        Some("desktop") => match args.get(1).map(String::as_str) {
            Some("install") => desktop::cmd_install_desktop(&args[2..]),
            Some("uninstall") => desktop::cmd_uninstall_desktop(&args[2..]),
            _ => {
                anyhow::bail!("usage: seedx desktop <install|uninstall> [project-dir] [--release]")
            }
        },
        Some("doctor") => commands::cmd_doctor(),
        Some(other) => anyhow::bail!("unknown command `{other}`; run `seedx --help`"),
    }
}

fn print_help() {
    println!(
        "seedx {} — Seedx Framework CLI\n\n\
        USAGE:\n  seedx <COMMAND> [ARGS]\n\n\
        COMMANDS:\n  \
          new <name> [--path <repo>]   Create a new Seedx desktop app\n  \
          dev [cargo-args...]          Run in dev watch mode (restarts on changes)\n  \
          build [cargo-args...]        Build release binary via Cargo\n  \
          check [cargo-args...]        Run Cargo type/compile checks\n  \
          clean [cargo-args...]        Clean Cargo build artifacts\n  \
          add <feature...>             Enable Seedx features in Cargo.toml (e.g. router, icons)\n  \
          features                     List available Seedx feature flags\n  \
          generate <component|page>    Generate a component or page stub\n  \
          install [dir] [--release]    Auto-generate .desktop launcher & install app icon\n  \
          uninstall [dir]              Remove installed .desktop launcher & app icon\n  \
          desktop <install|uninstall>  Manage Linux desktop entry & icon\n  \
          doctor                       Check Rust & GPUI system dependencies\n",
        env!("CARGO_PKG_VERSION")
    );
}
