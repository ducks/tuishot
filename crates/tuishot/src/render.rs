//! Helpers for rendering a Ratatui widget tree into a `Buffer` without a real
//! `Terminal`. This is the seam that lets existing TUIs be captured by tuishot
//! without refactoring their `draw(&mut Frame)` methods.

use ratatui::{buffer::Buffer, layout::Rect, Frame};

/// Render a `draw`-style closure into a fresh `Buffer` of the given size.
///
/// Equivalent to what `Terminal::draw` does, but with no backend. Useful when
/// your TUI already has a `fn draw(&mut self, f: &mut Frame)` method — you can
/// feed it directly into tuishot.
///
/// ```ignore
/// let buf = tuishot::render_to_buffer(100, 30, |f| {
///     my_screen.draw(f);
/// });
/// ```
pub fn render_to_buffer<F>(width: u16, height: u16, draw: F) -> Buffer
where
    F: FnOnce(&mut Frame),
{
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    // Ratatui's TestBackend + Terminal is the canonical way to get a Frame
    // without a real backend. We use it internally and copy out the buffer.
    let backend = ratatui::backend::TestBackend::new(width, height);
    let mut terminal = ratatui::Terminal::new(backend).expect("test backend init");
    terminal.draw(draw).expect("draw into test backend");
    // TestBackend exposes its buffer; copy it out so the caller can own it.
    buf.clone_from(terminal.backend().buffer());
    buf
}
