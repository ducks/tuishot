//! End-to-end: render → write → re-check → tamper → drift detected.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Borders, Paragraph, Widget},
};
use tuishot::Tuishot;

#[derive(Tuishot)]
enum Roundtrip {
    #[tuishot(name = "only")]
    Only,
}

impl RoundtripRender for Roundtrip {
    fn render(&self, buf: &mut Buffer, area: Rect) {
        Paragraph::new("roundtrip")
            .block(Block::default().borders(Borders::ALL))
            .render(area, buf);
    }
}

#[test]
fn create_then_check_then_drift_then_update() {
    // Output dir comes from `tuishot.toml` next to this crate's Cargo.toml.
    // First run: creates files, check_all is happy (Created is not Drift).
    Roundtrip::update_all().expect("initial capture");
    Roundtrip::check_all().expect("check after create");

    // Tamper with the file.
    let manifest = std::env!("CARGO_MANIFEST_DIR");
    // The test crate's tuishot.toml points at examples/out, which is also
    // where the minimal example writes — fine, different filename.
    let path = std::path::Path::new(manifest).join("examples/out/only.svg");
    let original = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{original}<!-- tampered -->")).unwrap();

    // check_all should detect drift now.
    let err = Roundtrip::check_all().expect_err("drift should be detected");
    assert!(format!("{err}").contains("drift"), "got: {err}");

    // update_all accepts it.
    Roundtrip::update_all().expect("update accepts drift");
    Roundtrip::check_all().expect("clean after update");

    // Clean up so successive test runs are reproducible.
    std::fs::remove_file(&path).ok();
}
