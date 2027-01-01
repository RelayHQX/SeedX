use gpui::{
    App, Bounds, Point, Size, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, px,
    size,
};
#[cfg(feature = "config")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "config")]
use std::path::Path;

/// Root configuration loaded from `Seedx.toml` (when `config` feature is enabled).
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "config", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "config", serde(default))]
pub struct SeedxConfig {
    pub app: AppConfigSection,
    pub window: WindowConfigSection,
    pub ui: UiConfigSection,
    pub build: BuildConfigSection,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "config", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "config", serde(default))]
pub struct AppConfigSection {
    pub name: String,
    pub version: String,
    pub identifier: String,
    pub icon: Option<String>,
}

impl Default for AppConfigSection {
    fn default() -> Self {
        Self {
            name: "Seedx App".to_string(),
            version: "0.1.0".to_string(),
            identifier: "com.example.seedxapp".to_string(),
            icon: None,
        }
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "config", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "config", serde(default))]
pub struct WindowConfigSection {
    pub title: String,
    pub width: f32,
    pub height: f32,
    pub min_width: Option<f32>,
    pub min_height: Option<f32>,
    pub resizable: bool,
    pub decorations: bool,
    pub centered: bool,
}

impl Default for WindowConfigSection {
    fn default() -> Self {
        Self {
            title: "Seedx App".to_string(),
            width: 1100.0,
            height: 720.0,
            min_width: Some(640.0),
            min_height: Some(480.0),
            resizable: true,
            decorations: true,
            centered: true,
        }
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "config", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "config", serde(default))]
pub struct UiConfigSection {
    pub theme: String,
    pub font: String,
}

impl Default for UiConfigSection {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            font: "Inter".to_string(),
        }
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "config", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "config", serde(default))]
pub struct BuildConfigSection {
    pub target: String,
}

impl Default for BuildConfigSection {
    fn default() -> Self {
        Self {
            target: "native".to_string(),
        }
    }
}

impl SeedxConfig {
    /// Loads `Seedx.toml` from `path` (requires `config` feature).
    #[cfg(feature = "config")]
    pub fn from_file(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        let parsed = toml::from_str(&raw)?;
        Ok(parsed)
    }

    /// Loads `./Seedx.toml` if present when `config` is enabled, otherwise returns defaults.
    pub fn load_or_default() -> Self {
        #[cfg(feature = "config")]
        {
            let path = Path::new("Seedx.toml");
            if path.exists() {
                match Self::from_file(path) {
                    Ok(cfg) => return cfg,
                    Err(err) => {
                        eprintln!("Warning: failed to parse Seedx.toml ({err}); using defaults");
                    }
                }
            }
        }
        Self::default()
    }

    /// Converts this configuration into GPUI's native `WindowOptions`.
    pub fn to_window_options(&self, cx: &App) -> WindowOptions {
        let win_size = size(px(self.window.width), px(self.window.height));
        let bounds = if self.window.centered {
            Bounds::centered(None, win_size, cx)
        } else {
            Bounds::new(Point::default(), win_size)
        };

        let min_size = match (self.window.min_width, self.window.min_height) {
            (Some(w), Some(h)) => Some(Size::new(px(w), px(h))),
            _ => None,
        };

        let title = if self.window.title.is_empty() {
            self.app.name.clone()
        } else {
            self.window.title.clone()
        };

        #[cfg(feature = "window-icon")]
        let icon = self
            .app
            .icon
            .as_deref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|bytes| decode_window_icon(&bytes));

        #[cfg(not(feature = "window-icon"))]
        let icon = None;

        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                ..Default::default()
            }),
            is_resizable: self.window.resizable,
            window_min_size: min_size,
            window_decorations: Some(if self.window.decorations {
                WindowDecorations::Server
            } else {
                WindowDecorations::Client
            }),
            app_id: (!self.app.identifier.is_empty()).then(|| self.app.identifier.clone()),
            icon,
            ..Default::default()
        }
    }
}

/// Decodes PNG bytes into a `gpui::WindowOptions`-compatible `Arc<image::RgbaImage>`.
#[cfg(feature = "window-icon")]
pub fn decode_window_icon(bytes: &[u8]) -> Option<std::sync::Arc<image::RgbaImage>> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
    let resized = if img.width() > 128 || img.height() > 128 {
        img.resize_exact(128, 128, image::imageops::FilterType::Lanczos3)
    } else {
        img
    };
    Some(std::sync::Arc::new(resized.to_rgba8()))
}

#[cfg(all(test, feature = "config"))]
mod tests {
    use super::*;

    #[test]
    fn parses_partial_seedx_toml_with_defaults() {
        let cfg: SeedxConfig = toml::from_str(
            r#"
            [app]
            name = "Test App"
            [window]
            width = 900
            "#,
        )
        .expect("valid toml");

        assert_eq!(cfg.app.name, "Test App");
        assert_eq!(cfg.window.width, 900.0);
        assert_eq!(cfg.window.height, 720.0);
        assert!(cfg.window.resizable);
        assert_eq!(cfg.ui.theme, "dark");
    }
}
