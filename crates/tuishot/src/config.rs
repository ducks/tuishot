//! Configuration surfaced by the derive macro's `#[tuishot(...)]` attrs.

/// Options parsed from `#[tuishot(output = "...", size = "WxH")]` on the enum.
#[derive(Debug, Clone)]
pub struct CaptureConfig {
    /// Directory to write SVGs into (relative to `CARGO_MANIFEST_DIR`).
    pub output_dir: String,
    pub width: u16,
    pub height: u16,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            output_dir: "docs/screens".to_string(),
            width: 100,
            height: 30,
        }
    }
}
