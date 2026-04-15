//! `tuishot.toml` — project-level configuration.
//!
//! The derive macro on the user's screen enum provides *identity* (what
//! screens exist, what they're called). All *visual* settings — output dir,
//! size, colors, font — live in `tuishot.toml` at the crate root. This keeps
//! the derive attrs minimal and means changing the look of your screenshots
//! doesn't require touching source code.
//!
//! Example `tuishot.toml`:
//!
//! ```toml
//! output = "docs/screens"
//! size = "100x30"
//! background = "#0d1117"
//! foreground = "#d0d0d0"
//! ```
//!
//! Every field is optional; defaults kick in when absent. The file itself is
//! also optional — if missing, all defaults apply.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Resolved configuration, with all defaults applied.
#[derive(Debug, Clone)]
pub struct CaptureConfig {
    pub output_dir: PathBuf,
    pub width: u16,
    pub height: u16,
    /// CSS color for the SVG background. `None` = transparent.
    pub background: Option<String>,
    /// Fallback foreground color for cells that inherit the terminal default.
    pub foreground: String,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            output_dir: PathBuf::from("docs/screens"),
            width: 100,
            height: 30,
            background: None,
            foreground: "#d0d0d0".to_string(),
        }
    }
}

/// Raw shape of `tuishot.toml`. All fields optional so missing files and
/// partial files both work.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    output: Option<String>,
    size: Option<String>,
    background: Option<String>,
    foreground: Option<String>,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse {path}: {source}")]
    Parse {
        path: String,
        #[source]
        source: toml::de::Error,
    },

    #[error("invalid size {value:?} in {path}: expected WxH, e.g. \"100x30\"")]
    BadSize { path: String, value: String },
}

/// Load config from `<manifest_dir>/tuishot.toml`. Missing file → defaults.
pub fn load_from_manifest_dir(manifest_dir: &Path) -> Result<CaptureConfig, ConfigError> {
    let path = manifest_dir.join("tuishot.toml");
    let display = path.display().to_string();

    let raw: RawConfig = match std::fs::read_to_string(&path) {
        Ok(text) => toml::from_str(&text).map_err(|source| ConfigError::Parse {
            path: display.clone(),
            source,
        })?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => RawConfig::default(),
        Err(source) => {
            return Err(ConfigError::Io {
                path: display,
                source,
            })
        }
    };

    let mut cfg = CaptureConfig::default();

    if let Some(out) = raw.output {
        cfg.output_dir = manifest_dir.join(out);
    } else {
        cfg.output_dir = manifest_dir.join(cfg.output_dir);
    }

    if let Some(size) = raw.size {
        let (w, h) = size.split_once('x').ok_or_else(|| ConfigError::BadSize {
            path: display.clone(),
            value: size.clone(),
        })?;
        cfg.width = w.trim().parse().map_err(|_| ConfigError::BadSize {
            path: display.clone(),
            value: size.clone(),
        })?;
        cfg.height = h.trim().parse().map_err(|_| ConfigError::BadSize {
            path: display,
            value: size,
        })?;
    }

    if let Some(bg) = raw.background {
        cfg.background = if bg.eq_ignore_ascii_case("transparent") || bg.is_empty() {
            None
        } else {
            Some(bg)
        };
    }

    if let Some(fg) = raw.foreground {
        cfg.foreground = fg;
    }

    Ok(cfg)
}
