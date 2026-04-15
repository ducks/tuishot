//! # tuishot
//!
//! Snapshot testing for Ratatui TUIs. Declare the canonical screens of your
//! TUI as an enum, derive [`Tuishot`], and capture them as SVG. Wire the
//! capture step into `cargo test` or CI and your documentation screenshots
//! can never drift from reality.
//!
//! ## Quickstart
//!
//! 1. Create `tuishot.toml` at your crate root (optional — defaults work):
//!    ```toml
//!    output = "docs/screens"
//!    size = "100x30"
//!    background = "#0d1117"
//!    ```
//!
//! 2. Declare your screens next to the code that renders them:
//!    ```ignore
//!    #[cfg(test)]
//!    mod shots {
//!        use super::*;
//!        use tuishot::Tuishot;
//!
//!        #[derive(Tuishot)]
//!        enum HomeShot {
//!            #[tuishot(name = "home", description = "Initial view on launch")]
//!            Home,
//!            #[tuishot(name = "about", description = "About panel")]
//!            About,
//!        }
//!
//!        impl HomeShotRender for HomeShot {
//!            fn render(&self, buf: &mut ratatui::buffer::Buffer, area: ratatui::layout::Rect) {
//!                // draw your screen into `buf`
//!            }
//!        }
//!
//!        #[test]
//!        fn capture() { HomeShot::check_all().unwrap(); }
//!    }
//!    ```
//!
//! 3. `cargo test` fails on drift; `TUISHOT_UPDATE=1 cargo test` accepts it.

pub mod capture;
pub mod config;
pub mod diff;
pub mod render;
pub mod svg;

pub use capture::{Capture, CaptureError, CaptureOutcome};
pub use config::{CaptureConfig, ConfigError};
pub use render::render_to_buffer;
pub use svg::buffer_to_svg;

// Re-export the derive so users only need `use tuishot::Tuishot;`
pub use tuishot_derive::Tuishot;
