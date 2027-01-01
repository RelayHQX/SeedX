use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct PartialSeedxToml {
    app: PartialAppSection,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct PartialAppSection {
    name: String,
    identifier: String,
    icon: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PartialCargoToml {
    package: Option<PartialPackageSection>,
}

#[derive(Debug, Deserialize)]
struct PartialPackageSection {
    name: String,
}

struct DesktopTarget {
    project_dir: PathBuf,
    app_name: String,
    app_id: String,
    package_name: String,
    icon_path: Option<PathBuf>,
}

pub fn cmd_install_desktop(args: &[String]) -> Result<()> {
    let mut release = false;
    let mut project_arg: Option<String> = None;

    for arg in args {
        match arg.as_str() {
            "--release" | "-r" => release = true,
            other if !other.starts_with('-') && project_arg.is_none() => {
                project_arg = Some(other.to_string());
            }
            other => bail!("unknown flag `{other}` for `seedx install`"),
        }
    }

    let target = resolve_target(project_arg.as_deref())?;

    if !cfg!(target_os = "linux") {
        bail!("`seedx install` desktop entry generation is currently supported on Linux");
    }

    // Build the application binary first so Exec= points to an existing executable.
    let manifest_path = target.project_dir.join("Cargo.toml");
    let mut build_cmd = Command::new("cargo");
    build_cmd
        .arg("build")
        .arg("--manifest-path")
        .arg(&manifest_path);
    if release {
        build_cmd.arg("--release");
    }
    println!("Building `{}`...", target.package_name);
    let status = build_cmd
        .status()
        .context("failed to invoke `cargo build`")?;
    if !status.success() {
        bail!("`cargo build` failed with status {status}");
    }

    let target_root = find_target_dir(&target.project_dir)?;
    let profile_dir = if release { "release" } else { "debug" };
    let bin_path = fs::canonicalize(target_root.join(profile_dir).join(&target.package_name))
        .with_context(|| {
            format!(
                "built binary not found at {}",
                target_root
                    .join(profile_dir)
                    .join(&target.package_name)
                    .display()
            )
        })?;

    let data_home = xdg_data_home()?;
    let apps_dir = data_home.join("applications");
    fs::create_dir_all(&apps_dir)?;

    let icon_field = if let Some(icon_src) = &target.icon_path {
        let ext = icon_src
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();
        let icon_subdir = if ext == "svg" {
            "scalable/apps"
        } else {
            "512x512/apps"
        };
        let icons_dir = data_home.join("icons/hicolor").join(icon_subdir);
        fs::create_dir_all(&icons_dir)?;
        let dest_icon = icons_dir.join(format!("{}.{}", target.app_id, ext));
        fs::copy(icon_src, &dest_icon).with_context(|| {
            format!(
                "failed to copy icon from {} to {}",
                icon_src.display(),
                dest_icon.display()
            )
        })?;
        println!("Installed icon: {}", dest_icon.display());
        target.app_id.clone()
    } else {
        println!("Note: no icon found in Seedx.toml or assets/icons/; using generic icon name");
        "application-x-executable".to_string()
    };

    let desktop_content = format!(
        "[Desktop Entry]\n\
         Version=1.0\n\
         Type=Application\n\
         Name={name}\n\
         GenericName={name}\n\
         Comment={name} desktop application\n\
         Exec={exec} %F\n\
         Icon={icon}\n\
         Terminal=false\n\
         Categories=Utility;Development;\n\
         StartupNotify=true\n\
         StartupWMClass={id}\n",
        name = target.app_name,
        exec = bin_path.display(),
        icon = icon_field,
        id = target.app_id,
    );

    let desktop_path = apps_dir.join(format!("{}.desktop", target.app_id));
    fs::write(&desktop_path, desktop_content)?;
    println!("Installed launcher: {}", desktop_path.display());

    refresh_linux_desktop_caches(&apps_dir);
    println!(
        "Done! `{}` is now registered for your app launcher and running-app taskbar.",
        target.app_name
    );
    Ok(())
}

pub fn cmd_uninstall_desktop(args: &[String]) -> Result<()> {
    let project_arg = args.first().map(String::as_str);
    let target = resolve_target(project_arg)?;

    if !cfg!(target_os = "linux") {
        bail!("`seedx uninstall` desktop entry removal is currently supported on Linux");
    }

    let data_home = xdg_data_home()?;
    let apps_dir = data_home.join("applications");
    let desktop_path = apps_dir.join(format!("{}.desktop", target.app_id));
    if desktop_path.exists() {
        fs::remove_file(&desktop_path)?;
        println!("Removed launcher: {}", desktop_path.display());
    }

    for rel in [
        format!("icons/hicolor/512x512/apps/{}.png", target.app_id),
        format!("icons/hicolor/scalable/apps/{}.svg", target.app_id),
    ] {
        let icon_file = data_home.join(rel);
        if icon_file.exists() {
            fs::remove_file(&icon_file)?;
            println!("Removed icon: {}", icon_file.display());
        }
    }

    refresh_linux_desktop_caches(&apps_dir);
    Ok(())
}

fn resolve_target(project_arg: Option<&str>) -> Result<DesktopTarget> {
    let project_dir = match project_arg {
        Some(dir) => fs::canonicalize(dir)
            .with_context(|| format!("project directory `{dir}` does not exist"))?,
        None => std::env::current_dir()?,
    };

    let cargo_toml_path = project_dir.join("Cargo.toml");
    if !cargo_toml_path.exists() {
        bail!("no Cargo.toml found in {}", project_dir.display());
    }
    let cargo_raw = fs::read_to_string(&cargo_toml_path)?;
    let cargo_parsed: PartialCargoToml = toml::from_str(&cargo_raw)?;
    let package_name = cargo_parsed.package.map(|p| p.name).ok_or_else(|| {
        anyhow::anyhow!(
            "{} is not a binary package (missing [package])",
            cargo_toml_path.display()
        )
    })?;

    let seed_toml_path = project_dir.join("Seedx.toml");
    let seed_cfg: PartialSeedxToml = if seed_toml_path.exists() {
        let raw = fs::read_to_string(&seed_toml_path)?;
        toml::from_str(&raw)
            .with_context(|| format!("failed to parse {}", seed_toml_path.display()))?
    } else {
        PartialSeedxToml::default()
    };

    let app_name = if seed_cfg.app.name.trim().is_empty() {
        package_name.clone()
    } else {
        seed_cfg.app.name
    };

    let app_id = if seed_cfg.app.identifier.trim().is_empty() {
        format!("dev.seedx.{}", package_name.replace('-', ""))
    } else {
        seed_cfg.app.identifier
    };

    let icon_path = resolve_icon_path(&project_dir, seed_cfg.app.icon.as_deref());

    Ok(DesktopTarget {
        project_dir,
        app_name,
        app_id,
        package_name,
        icon_path,
    })
}

fn resolve_icon_path(project_dir: &Path, configured: Option<&str>) -> Option<PathBuf> {
    if let Some(raw) = configured {
        let direct = project_dir.join(raw);
        if direct.is_file() {
            return Some(direct);
        }
        let cwd_rel = PathBuf::from(raw);
        if cwd_rel.is_file() {
            return fs::canonicalize(cwd_rel).ok();
        }
    }

    for candidate in [
        "assets/icons/app-icon.png",
        "assets/icons/icon.png",
        "assets/icons/app-icon.svg",
    ] {
        let path = project_dir.join(candidate);
        if path.is_file() {
            return Some(path);
        }
    }

    None
}

fn find_target_dir(project_dir: &Path) -> Result<PathBuf> {
    if let Ok(env_target) = std::env::var("CARGO_TARGET_DIR") {
        return Ok(PathBuf::from(env_target));
    }

    for ancestor in project_dir.ancestors() {
        let cargo = ancestor.join("Cargo.toml");
        if cargo.is_file()
            && let Ok(text) = fs::read_to_string(&cargo)
            && text.contains("[workspace]")
        {
            return Ok(ancestor.join("target"));
        }
    }

    Ok(project_dir.join("target"))
}

fn xdg_data_home() -> Result<PathBuf> {
    if let Ok(dir) = std::env::var("XDG_DATA_HOME")
        && !dir.is_empty()
    {
        return Ok(PathBuf::from(dir));
    }
    let home = std::env::var("HOME").context("HOME environment variable is not set")?;
    Ok(PathBuf::from(home).join(".local/share"))
}

fn refresh_linux_desktop_caches(apps_dir: &Path) {
    let _ = Command::new("update-desktop-database")
        .arg(apps_dir)
        .output();
    let _ = Command::new("kbuildsycoca6").output();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_workspace_text_editor_target() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/text-editor");
        let target = resolve_target(Some(dir.to_str().unwrap())).expect("valid target");
        assert_eq!(target.app_name, "SeedxPad");
        assert_eq!(target.app_id, "dev.seedx.texteditor");
        assert_eq!(target.package_name, "text-editor");
        assert!(target.icon_path.is_some());
    }
}
