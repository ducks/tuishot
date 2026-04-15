# tuishot

Snapshot testing for Ratatui TUIs. Declare the canonical screens of your TUI
as an enum, derive `Tuishot`, and capture them as SVG. Wire the capture step
into `cargo test` or CI and your documentation screenshots can never drift
from reality.

```rust
use tuishot::{Capture, Tuishot};

#[derive(Tuishot)]
#[tuishot(output = "docs/screens", size = "100x30")]
enum AppScreen {
    #[tuishot(name = "home", description = "Initial view on launch")]
    Home,
    #[tuishot(name = "about", description = "About panel")]
    About,
}

// The derive generates a per-enum `AppScreenRender` trait and a `Capture`
// impl that forwards to it. You implement just the render logic.
impl AppScreenRender for AppScreen {
    fn render(&self, buf: &mut Buffer, area: Rect) {
        match self {
            Self::Home  => { /* render home into buf */ }
            Self::About => { /* render about into buf */ }
        }
    }
}

#[test]
fn screenshots() {
    AppScreen::check_all().unwrap();
}
```

- `cargo test` — fails if a screenshot has drifted.
- `TUISHOT_UPDATE=1 cargo test` — accept the new output.

Status: early prototype. First dogfood target: [claux](https://github.com/ducks/claux).
