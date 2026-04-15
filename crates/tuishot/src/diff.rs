//! Cell-grid diffs. Placeholder — once capture/check works end-to-end we'll
//! flesh this out so "line 12 col 34: 'foo' → 'bar'" is the default drift
//! output instead of raw SVG text diff.

use ratatui::buffer::Buffer;

#[derive(Debug, Clone)]
pub struct CellDiff {
    pub x: u16,
    pub y: u16,
    pub before: String,
    pub after: String,
}

/// Compare two buffers of the same size. Returns a list of differing cells.
pub fn diff_buffers(a: &Buffer, b: &Buffer) -> Vec<CellDiff> {
    let area = a.area();
    if area != b.area() {
        // Size drift is its own category; for now return empty and let the
        // SVG-level comparison catch it.
        return Vec::new();
    }
    let mut diffs = Vec::new();
    for y in 0..area.height {
        for x in 0..area.width {
            let ca = &a[(x, y)];
            let cb = &b[(x, y)];
            if ca.symbol() != cb.symbol() || ca.fg != cb.fg || ca.bg != cb.bg {
                diffs.push(CellDiff {
                    x,
                    y,
                    before: ca.symbol().to_string(),
                    after: cb.symbol().to_string(),
                });
            }
        }
    }
    diffs
}
