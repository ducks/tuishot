//! tuishot CLI — thin wrapper, delegates to the user's own binary/test target.
//!
//! The CLI is mostly a convenience: in practice users will invoke
//! `YourEnum::capture_all()` from a `#[test]` or `build.rs`, and run
//! `cargo test` in CI. But we ship a CLI for ad-hoc use and future expansion
//! (e.g. `tuishot review` UI, like `cargo insta review`).

fn main() {
    eprintln!("tuishot CLI — not yet implemented.");
    eprintln!();
    eprintln!("For now, invoke capture from a #[test]:");
    eprintln!();
    eprintln!("    #[test]");
    eprintln!("    fn screenshots() {{");
    eprintln!("        YourScreenEnum::check_all().unwrap();");
    eprintln!("    }}");
    eprintln!();
    eprintln!("To accept drift, set TUISHOT_UPDATE=1 and re-run.");
    std::process::exit(1);
}
