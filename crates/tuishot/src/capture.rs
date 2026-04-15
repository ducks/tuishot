//! The `Capture` trait and the check/update flow.
//!
//! Users implement `Capture::render` for their screen enum (via the per-enum
//! `{Name}Render` trait the derive emits). The derive generates `check_all`
//! and `update_all` on top of [`run_all`] here.

use ratatui::{buffer::Buffer, layout::Rect};
use std::path::{Path, PathBuf};
use thiserror::Error;

use crate::config::{self, CaptureConfig, ConfigError};
use crate::svg::buffer_to_svg;

/// Implemented by any screen enum `#[derive(Tuishot)]` expands to.
pub trait Capture {
    fn render(&self, buf: &mut Buffer, area: Rect);
    fn name(&self) -> &'static str;
    fn description(&self) -> Option<&'static str> {
        None
    }
}

/// What happened when capturing a single screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureOutcome {
    /// No file existed; a new one was written.
    Created,
    /// File matched what we would have written. No-op.
    Unchanged,
    /// File existed but contents differed. Written in update mode, surfaced
    /// as an error in check mode.
    Drifted,
}

#[derive(Debug, Error)]
pub enum CaptureError {
    #[error("io error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("drift detected: {names}")]
    Drift { names: String },

    #[error(transparent)]
    Config(#[from] ConfigError),
}

/// Mode for `run_all`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Fail if any screen has drifted.
    Check,
    /// Overwrite on drift. Use for intentional updates.
    Update,
}

/// Write `svg` to `path`, returning what happened.
fn write_svg(path: &Path, svg: &str, check: bool) -> Result<CaptureOutcome, CaptureError> {
    let path_str = path.display().to_string();
    match std::fs::read_to_string(path) {
        Ok(existing) if existing == svg => Ok(CaptureOutcome::Unchanged),
        Ok(_) if check => Ok(CaptureOutcome::Drifted),
        Ok(_) => {
            std::fs::write(path, svg).map_err(|source| CaptureError::Io {
                path: path_str.clone(),
                source,
            })?;
            Ok(CaptureOutcome::Drifted)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|source| CaptureError::Io {
                    path: path_str.clone(),
                    source,
                })?;
            }
            std::fs::write(path, svg).map_err(|source| CaptureError::Io {
                path: path_str.clone(),
                source,
            })?;
            Ok(CaptureOutcome::Created)
        }
        Err(source) => Err(CaptureError::Io {
            path: path_str,
            source,
        }),
    }
}

/// Render + write a single screen. Low-level; most callers want `run_all`.
pub fn capture_one<C: Capture>(
    screen: &C,
    cfg: &CaptureConfig,
    mode: Mode,
) -> Result<CaptureOutcome, CaptureError> {
    let area = Rect::new(0, 0, cfg.width, cfg.height);
    let mut buf = Buffer::empty(area);
    screen.render(&mut buf, area);
    let svg = buffer_to_svg(&buf, cfg);
    let path = cfg.output_dir.join(format!("{}.svg", screen.name()));
    write_svg(&path, &svg, matches!(mode, Mode::Check))
}

/// Resolve config + iterate every screen. The derive's generated
/// `check_all`/`update_all` delegate here.
///
/// `manifest_dir` is the path to the crate root containing `tuishot.toml`
/// (usually `env!("CARGO_MANIFEST_DIR")`). The `TUISHOT_UPDATE` env var
/// upgrades `Mode::Check` to `Mode::Update` so the same test target drives
/// both flows.
pub fn run_all<C, I>(manifest_dir: &str, mode: Mode, screens: I) -> Result<(), CaptureError>
where
    C: Capture,
    I: IntoIterator<Item = C>,
{
    let effective_mode = if std::env::var("TUISHOT_UPDATE").is_ok() {
        Mode::Update
    } else {
        mode
    };
    let cfg = config::load_from_manifest_dir(&PathBuf::from(manifest_dir))?;

    let mut drifted: Vec<String> = Vec::new();
    for screen in screens {
        let outcome = capture_one(&screen, &cfg, effective_mode)?;
        if matches!(effective_mode, Mode::Check) && matches!(outcome, CaptureOutcome::Drifted) {
            drifted.push(screen.name().to_string());
        }
    }

    if !drifted.is_empty() {
        return Err(CaptureError::Drift {
            names: drifted.join(", "),
        });
    }
    Ok(())
}
