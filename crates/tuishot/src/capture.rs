//! The `Capture` trait and the check/update flow.
//!
//! Users implement `Capture::render` for their screen enum; the derive macro
//! generates `capture_all`, `check_all`, and `update_all` on top of it.

use ratatui::{buffer::Buffer, layout::Rect};
use std::path::Path;
use thiserror::Error;

use crate::svg::buffer_to_svg;

/// Implement this for your screen enum. The derive macro generates the
/// surrounding machinery (variant iteration, file I/O, diffing).
///
/// `render` must be pure — given the same state it must produce the same
/// buffer. Anything time-dependent, random, or env-dependent must be fed in
/// via the enum itself.
pub trait Capture {
    /// Render this screen's canonical state into `buf`, confined to `area`.
    fn render(&self, buf: &mut Buffer, area: Rect);

    /// The filename stem this screen saves under (from `#[tuishot(name = ...)]`).
    fn name(&self) -> &'static str;

    /// Optional human-readable description (from `#[tuishot(description = ...)]`).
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
    /// File existed but contents differed. In `update` mode the file was
    /// overwritten; in `check` mode this is surfaced as an error.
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

    #[error("drift detected in {path} — run with --update to accept")]
    Drift { path: String },
}

/// Write `svg` to `path`, returning what happened.
///
/// - `check = true`: returns `Drifted` when contents differ (caller decides to
///   fail). Still writes new files that don't exist yet.
/// - `check = false`: overwrites on drift (update mode).
pub fn write_svg(path: &Path, svg: &str, check: bool) -> Result<CaptureOutcome, CaptureError> {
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

/// Capture a single screen to an SVG file. Used by the derive-generated code.
pub fn capture_one<C: Capture>(
    screen: &C,
    output_dir: &Path,
    width: u16,
    height: u16,
    check: bool,
) -> Result<CaptureOutcome, CaptureError> {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    screen.render(&mut buf, area);
    let svg = buffer_to_svg(&buf);
    let path = output_dir.join(format!("{}.svg", screen.name()));
    write_svg(&path, &svg, check)
}
