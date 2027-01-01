use anyhow::{Result, bail};
use std::fs;
use std::path::Path;

pub struct FeatureSpec {
    pub name: &'static str,
    pub crate_hint: &'static str,
    pub summary: &'static str,
    pub symbols: &'static [&'static str],
}

pub const FEATURES: &[FeatureSpec] = &[
    FeatureSpec {
        name: "ui",
        crate_hint: "seedx-ui",
        summary: "Layout primitives (column, row, container, scroll_view) and core widgets (text, button, badge, divider)",
        symbols: &[
            "column",
            "row",
            "container",
            "scroll_view",
            "spacer",
            "text",
            "button",
            "badge",
            "divider",
        ],
    },
    FeatureSpec {
        name: "state",
        crate_hint: "seedx-core/state",
        summary: "Reactive State<T>, Shared<T>, Derived<T>, and ViewContext::watch",
        symbols: &["State", "Shared", "Derived", "state", "derived", "watch"],
    },
    FeatureSpec {
        name: "router",
        crate_hint: "seedx-core/router",
        summary: "Typed Router<R> with history (back/forward) and PathRouter",
        symbols: &["Router", "PathRouter"],
    },
    FeatureSpec {
        name: "config",
        crate_hint: "seedx-core/config",
        summary: "TOML parsing for Seedx.toml via SeedxConfig::from_file and automatic startup loading",
        symbols: &["from_file"],
    },
    FeatureSpec {
        name: "icons",
        crate_hint: "seedx-ui/icons",
        summary: "SVG icon(), icon_path(), Button::icon(), and PNG app_icon()",
        symbols: &["icon", "icon_path", "Icon", "app_icon", "AppIcon"],
    },
    FeatureSpec {
        name: "window-icon",
        crate_hint: "seedx-core/window-icon",
        summary: "Decode PNG bytes into OS window icons via App::icon_png() and App::icon_path()",
        symbols: &["icon_png", "icon_path", "decode_window_icon"],
    },
    FeatureSpec {
        name: "input",
        crate_hint: "seedx-ui/input",
        summary: "Interactive text Input component and InputState",
        symbols: &["input", "Input", "InputState"],
    },
    FeatureSpec {
        name: "macros",
        crate_hint: "seedx-macros",
        summary: "Optional procedural macros (seedx::macros)",
        symbols: &["macros"],
    },
    FeatureSpec {
        name: "full",
        crate_hint: "seedx (all modules)",
        summary: "Enables all Seedx features at once",
        symbols: &[],
    },
];

pub fn cmd_features() {
    println!("Available `seedx` features:");
    for spec in FEATURES {
        println!(
            "  {:<12} [{}] — {}",
            spec.name, spec.crate_hint, spec.summary
        );
    }
    println!("\nEnable one with: seedx add <feature>");
}

pub fn cmd_add(features_to_add: &[String]) -> Result<()> {
    if features_to_add.is_empty() {
        cmd_features();
        return Ok(());
    }

    for feat in features_to_add {
        if !FEATURES.iter().any(|s| s.name == feat) {
            let valid: Vec<&str> = FEATURES.iter().map(|s| s.name).collect();
            bail!(
                "unknown feature `{feat}`. Valid features: {}",
                valid.join(", ")
            );
        }
    }

    let cargo_path = Path::new("Cargo.toml");
    if !cargo_path.exists() {
        bail!("no Cargo.toml found in the current directory");
    }

    let raw = fs::read_to_string(cargo_path)?;
    let updated = add_features_to_cargo_toml(&raw, features_to_add)?;
    fs::write(cargo_path, updated)?;

    println!("Enabled seedx feature(s): {}", features_to_add.join(", "));
    Ok(())
}

pub fn add_features_to_cargo_toml(raw: &str, features_to_add: &[String]) -> Result<String> {
    let mut lines: Vec<String> = raw.lines().map(ToString::to_string).collect();
    let mut found_idx = None;

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("seedx ") || trimmed.starts_with("seedx=") {
            found_idx = Some(idx);
            break;
        }
    }

    let idx = found_idx
        .ok_or_else(|| anyhow::anyhow!("could not find a `seedx` dependency line in Cargo.toml"))?;

    let original_line = lines[idx].clone();
    let new_line = rewrite_seedx_dependency_line(&original_line, features_to_add)?;
    lines[idx] = new_line;

    let mut out = lines.join("\n");
    if raw.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

fn rewrite_seedx_dependency_line(line: &str, to_add: &[String]) -> Result<String> {
    let Some((_, rhs)) = line.split_once('=') else {
        bail!("unexpected `seedx` dependency format: {line}");
    };
    let rhs_trimmed = rhs.trim();

    if rhs_trimmed.starts_with('"') {
        let quoted_feats: Vec<String> = to_add.iter().map(|f| format!("\"{f}\"")).collect();
        return Ok(format!(
            "seedx = {{ version = {rhs_trimmed}, features = [{}] }}",
            quoted_feats.join(", ")
        ));
    }

    if !rhs_trimmed.starts_with('{') || !rhs_trimmed.ends_with('}') {
        bail!(
            "please edit `seedx` features manually in Cargo.toml (unsupported inline syntax: {line})"
        );
    }

    let inner = &rhs_trimmed[1..rhs_trimmed.len() - 1];
    if let Some(feat_pos) = inner.find("features") {
        let after = &inner[feat_pos..];
        let open_bracket = after
            .find('[')
            .ok_or_else(|| anyhow::anyhow!("malformed `features` array in: {line}"))?;
        let close_bracket = after[open_bracket..]
            .find(']')
            .ok_or_else(|| anyhow::anyhow!("malformed `features` array in: {line}"))?
            + open_bracket;

        let existing_raw = &after[open_bracket + 1..close_bracket];
        let mut feats: Vec<String> = existing_raw
            .split(',')
            .map(|s| s.trim().trim_matches('"').to_string())
            .filter(|s| !s.is_empty())
            .collect();

        for f in to_add {
            if !feats.iter().any(|e| e == f) {
                feats.push(f.clone());
            }
        }

        let new_array = feats
            .iter()
            .map(|f| format!("\"{f}\""))
            .collect::<Vec<_>>()
            .join(", ");

        let prefix = &inner[..feat_pos + open_bracket + 1];
        let suffix = &inner[feat_pos + close_bracket..];
        return Ok(format!("seedx = {{{prefix}{new_array}{suffix}}}"));
    }

    let quoted_feats: Vec<String> = to_add.iter().map(|f| format!("\"{f}\"")).collect();
    let trimmed_inner = inner.trim();
    Ok(format!(
        "seedx = {{ {trimmed_inner}, features = [{}] }}",
        quoted_feats.join(", ")
    ))
}

/// Inspects compiler diagnostics and prints actionable Seedx feature / setup hints.
pub fn print_diagnostics_hints(stderr: &str) {
    let mut matched: Vec<(&str, &str, &str)> = Vec::new();

    for spec in FEATURES {
        if spec.symbols.is_empty() {
            continue;
        }
        let hit = spec.symbols.iter().find(|sym| {
            stderr.contains(&format!("`{sym}`"))
                || stderr.contains(&format!("no method named `{sym}`"))
                || stderr.contains(&format!("cannot find function `{sym}`"))
                || stderr.contains(&format!("cannot find struct `{sym}`"))
                || stderr.contains(&format!("unresolved import `seedx::prelude::{sym}`"))
                || stderr.contains(&format!("cannot find value `{sym}`"))
        });
        if let Some(sym) = hit {
            matched.push((sym, spec.name, spec.crate_hint));
        }
    }

    if !matched.is_empty() {
        eprintln!("\n[seedx] Missing feature(s) detected:");
        for (sym, feat, crate_hint) in matched {
            eprintln!(
                "  - `{sym}` requires feature `{feat}` ({crate_hint}).\n    Fix: run `seedx add {feat}`"
            );
        }
    }

    if stderr.contains("yeslogic-fontconfig-sys") && stderr.contains("fontconfig.pc") {
        eprintln!(
            "\n[seedx] Fontconfig development package was not found.\n  \
            Fix: add `RUST_FONTCONFIG_DLOPEN = \"1\"` under `[env]` in `.cargo/config.toml`\n  \
            or install `fontconfig-devel` (Fedora) / `libfontconfig1-dev` (Debian/Ubuntu)."
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_features_to_string_and_table_deps() {
        let simple = "[dependencies]\nseedx = \"0.1.1\"\n";
        let out = add_features_to_cargo_toml(simple, &["router".into()]).unwrap();
        assert!(out.contains(r#"seedx = { version = "0.1.1", features = ["router"] }"#));

        let with_feats = r#"[dependencies]
seedx = { version = "0.1.1", features = ["router"] }
"#;
        let out2 =
            add_features_to_cargo_toml(with_feats, &["icons".into(), "router".into()]).unwrap();
        assert!(out2.contains(r#"features = ["router", "icons"]"#));
    }
}
