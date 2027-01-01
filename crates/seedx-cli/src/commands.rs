use crate::{features, templates};
use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, SystemTime};
use walkdir::WalkDir;

pub fn cmd_new(args: &[String]) -> Result<()> {
    let mut name: Option<&str> = None;
    let mut seedx_path: Option<&str> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--path" => {
                let p = args
                    .get(i + 1)
                    .ok_or_else(|| anyhow::anyhow!("`--path` requires a directory argument"))?;
                seedx_path = Some(p.as_str());
                i += 2;
            }
            arg if !arg.starts_with('-') && name.is_none() => {
                name = Some(arg);
                i += 1;
            }
            other => bail!(
                "unknown argument `{other}`; usage: seedx new <app-name> [--path <seedx-repo>]"
            ),
        }
    }

    let name =
        name.ok_or_else(|| anyhow::anyhow!("usage: seedx new <app-name> [--path <seedx-repo>]"))?;
    let root = PathBuf::from(name);
    if root.exists() {
        bail!("directory `{name}` already exists");
    }
    let pkg_name = root
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(name);

    let dirs = [
        ".cargo",
        "assets/icons",
        "assets/fonts",
        "src/pages",
        "src/components",
        "src/layouts",
        "src/state",
        "src/services",
        "src/theme",
    ];
    for dir in dirs {
        fs::create_dir_all(root.join(dir))?;
    }

    let files: Vec<(&str, String)> = vec![
        ("Cargo.toml", templates::cargo_toml(pkg_name, seedx_path)),
        (
            ".cargo/config.toml",
            templates::cargo_config_toml().to_string(),
        ),
        ("Seedx.toml", templates::seed_toml(pkg_name)),
        ("src/main.rs", templates::main_rs().to_string()),
        ("src/app.rs", templates::app_rs(pkg_name)),
        ("src/layouts/mod.rs", templates::layouts_mod().to_string()),
        (
            "src/layouts/app_layout.rs",
            templates::app_layout().to_string(),
        ),
        ("src/pages/mod.rs", templates::pages_mod().to_string()),
        ("src/pages/home.rs", templates::home_page().to_string()),
        (
            "src/components/mod.rs",
            templates::components_mod().to_string(),
        ),
        (
            "src/components/button.rs",
            templates::button_component().to_string(),
        ),
        ("src/state/mod.rs", templates::state_mod().to_string()),
        ("src/services/mod.rs", templates::services_mod().to_string()),
        ("src/theme/mod.rs", templates::theme_mod().to_string()),
    ];

    for (rel, content) in files {
        fs::write(root.join(rel), content)?;
    }

    println!("Created Seedx application `{name}`.");
    println!(
        "Next steps:\n  cd {name}\n  seedx dev\n  seedx install   # optional: install Linux launcher & app icon"
    );
    Ok(())
}

pub fn cmd_cargo(subcommand: &str, extra_args: &[String]) -> Result<()> {
    let status = Command::new("cargo")
        .arg(subcommand)
        .args(extra_args)
        .status()
        .with_context(|| format!("failed to invoke `cargo {subcommand}`"))?;

    if !status.success() {
        if subcommand == "check" {
            print_check_hints(extra_args);
        }
        bail!("`cargo {subcommand}` exited with status {status}");
    }
    Ok(())
}

pub fn cmd_dev(extra_args: &[String]) -> Result<()> {
    println!("Starting Seedx dev watcher (watching src/ and Seedx.toml)...");
    let mut child = spawn_run(extra_args)?;
    let mut snapshot = collect_timestamps();

    loop {
        std::thread::sleep(Duration::from_millis(500));

        if let Some(status) = child.try_wait()? {
            if !status.success() {
                print_check_hints(extra_args);
            }
            println!("App exited ({status}). Waiting for file changes to restart...");
            loop {
                std::thread::sleep(Duration::from_millis(500));
                let next = collect_timestamps();
                if next != snapshot {
                    snapshot = next;
                    println!("Change detected, restarting...");
                    child = spawn_run(extra_args)?;
                    break;
                }
            }
            continue;
        }

        let next = collect_timestamps();
        if next != snapshot {
            snapshot = next;
            println!("Change detected, restarting app...");
            let _ = child.kill();
            let _ = child.wait();
            child = spawn_run(extra_args)?;
        }
    }
}

fn print_check_hints(extra_args: &[String]) {
    let mut cmd = Command::new("cargo");
    cmd.arg("check");
    for arg in extra_args {
        if arg == "--" {
            break;
        }
        cmd.arg(arg);
    }
    if let Ok(output) = cmd.output()
        && !output.status.success()
    {
        let stderr = String::from_utf8_lossy(&output.stderr);
        features::print_diagnostics_hints(&stderr);
    }
}

fn spawn_run(extra_args: &[String]) -> Result<Child> {
    Command::new("cargo")
        .arg("run")
        .args(extra_args)
        .spawn()
        .context("failed to start `cargo run`")
}

fn collect_timestamps() -> HashMap<PathBuf, SystemTime> {
    let mut map = HashMap::new();
    for root in ["src", "crates", "examples", "Seedx.toml", "Cargo.toml"] {
        let path = Path::new(root);
        if !path.exists() {
            continue;
        }
        for entry in WalkDir::new(path).into_iter().filter_map(Result::ok) {
            if entry.file_type().is_file()
                && let Ok(meta) = entry.metadata()
                && let Ok(mtime) = meta.modified()
            {
                map.insert(entry.into_path(), mtime);
            }
        }
    }
    map
}

pub fn cmd_generate(kind: &str, name: &str) -> Result<()> {
    let file_stem = to_snake_case(name);
    let struct_name = to_pascal_case(name);

    match kind {
        "component" => {
            let dir = Path::new("src/components");
            fs::create_dir_all(dir)?;
            let target = dir.join(format!("{file_stem}.rs"));
            if target.exists() {
                bail!("{} already exists", target.display());
            }
            fs::write(&target, templates::component_stub(&struct_name))?;
            println!(
                "Generated component `{struct_name}` at {}",
                target.display()
            );
        }
        "page" => {
            let dir = Path::new("src/pages");
            fs::create_dir_all(dir)?;
            let target = dir.join(format!("{file_stem}.rs"));
            if target.exists() {
                bail!("{} already exists", target.display());
            }
            fs::write(&target, templates::page_stub(&struct_name))?;
            println!("Generated page `{struct_name}` at {}", target.display());
        }
        other => bail!("unknown generator `{other}`; expected `component` or `page`"),
    }

    Ok(())
}

pub fn cmd_doctor() -> Result<()> {
    println!("Seedx Doctor — Environment Check");
    println!("--------------------------------");

    check_tool("rustc", &["--version"]);
    check_tool("cargo", &["--version"]);
    check_tool("pkg-config", &["--version"]);

    if cfg!(target_os = "linux") {
        check_pkg("fontconfig");
        check_pkg("xkbcommon");
        check_pkg("wayland-client");
        check_pkg("vulkan");

        let dlopen = std::env::var_os("RUST_FONTCONFIG_DLOPEN").is_some()
            || Path::new(".cargo/config.toml")
                .exists()
                .then(|| fs::read_to_string(".cargo/config.toml").ok())
                .flatten()
                .is_some_and(|s| s.contains("RUST_FONTCONFIG_DLOPEN"));
        println!(
            "  fontconfig dlopen fallback: {}",
            if dlopen { "enabled" } else { "disabled" }
        );
    }

    Ok(())
}

fn check_tool(bin: &str, args: &[&str]) {
    match Command::new(bin).args(args).output() {
        Ok(out) if out.status.success() => {
            let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
            println!("  [ok] {bin}: {ver}");
        }
        _ => println!("  [missing] {bin}"),
    }
}

fn check_pkg(pkg: &str) {
    match Command::new("pkg-config")
        .args(["--modversion", pkg])
        .output()
    {
        Ok(out) if out.status.success() => {
            let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
            println!("  [ok] pkg-config `{pkg}`: {ver}");
        }
        _ => println!("  [warn] pkg-config `{pkg}` not found"),
    }
}

fn to_snake_case(input: &str) -> String {
    let mut out = String::new();
    for (idx, ch) in input.chars().enumerate() {
        if ch == '-' || ch == ' ' {
            out.push('_');
        } else if ch.is_uppercase() {
            if idx > 0 && !out.ends_with('_') {
                out.push('_');
            }
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn to_pascal_case(input: &str) -> String {
    input
        .split(['_', '-', ' '])
        .filter(|s| !s.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}
