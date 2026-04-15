//! Buffer → SVG conversion.
//!
//! Monospace grid: a single full-canvas background rect (from config), per-cell
//! bg rects for any non-default cell, and one `<text>` per row containing
//! `<tspan>` runs grouped by style. Text stays selectable in the rendered doc.

use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier},
};

use crate::config::CaptureConfig;

// Integer cell dimensions keep background rects flush (no sub-pixel gaps).
const CELL_W: u32 = 8;
const CELL_H: u32 = 17;
const FONT_SIZE: u32 = 14;
const FONT_FAMILY: &str = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";

/// Render a terminal `Buffer` to a standalone SVG string, honoring the
/// visual settings in `cfg`.
pub fn buffer_to_svg(buf: &Buffer, cfg: &CaptureConfig) -> String {
    let area = buf.area();
    let w = area.width as u32 * CELL_W;
    let h = area.height as u32 * CELL_H;

    let mut out = String::with_capacity((area.width as usize * area.height as usize) * 32);
    out.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" font-family="{FONT_FAMILY}" font-size="{FONT_SIZE}">"#
    ));

    // Canvas background (from config). Skipped when `background` is None.
    if let Some(bg) = &cfg.background {
        out.push_str(&format!(
            r#"<rect x="0" y="0" width="{w}" height="{h}" fill="{bg}"/>"#
        ));
    }

    // Per-cell background rects for anything that isn't Reset.
    for y in 0..area.height {
        for x in 0..area.width {
            let cell = &buf[(x, y)];
            if let Some(hex) = color_to_hex(cell.bg) {
                out.push_str(&format!(
                    r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#,
                    x as u32 * CELL_W,
                    y as u32 * CELL_H,
                    CELL_W,
                    CELL_H,
                    hex
                ));
            }
        }
    }

    // Text layer.
    for y in 0..area.height {
        let baseline = y as u32 * CELL_H + (FONT_SIZE * 13 / 16); // ~0.81 * CELL_H
        out.push_str(&format!(
            r#"<text x="0" y="{baseline}" xml:space="preserve">"#
        ));

        let mut x = 0u16;
        while x < area.width {
            let cell = &buf[(x, y)];
            let fg = color_to_hex(cell.fg).unwrap_or_else(|| cfg.foreground.clone());
            let bold = cell.modifier.contains(Modifier::BOLD);
            let italic = cell.modifier.contains(Modifier::ITALIC);
            let underline = cell.modifier.contains(Modifier::UNDERLINED);

            // Collect a run of cells with the same style.
            let start_x = x;
            let mut run = String::new();
            while x < area.width {
                let c = &buf[(x, y)];
                if c.fg != cell.fg || c.modifier != cell.modifier {
                    break;
                }
                run.push_str(&escape(c.symbol()));
                x += 1;
            }

            let mut attrs = format!(r#"x="{}" fill="{}""#, start_x as u32 * CELL_W, fg);
            if bold {
                attrs.push_str(r#" font-weight="bold""#);
            }
            if italic {
                attrs.push_str(r#" font-style="italic""#);
            }
            if underline {
                attrs.push_str(r#" text-decoration="underline""#);
            }

            out.push_str(&format!("<tspan {attrs}>{run}</tspan>"));
        }

        out.push_str("</text>");
    }

    out.push_str("</svg>");
    out
}

/// Map a Ratatui `Color` to a CSS hex string. Returns `None` for `Reset`
/// (caller applies a fallback for fg, skips the cell bg).
fn color_to_hex(c: Color) -> Option<String> {
    let rgb = match c {
        Color::Reset => return None,
        Color::Black => (0, 0, 0),
        Color::Red => (205, 49, 49),
        Color::Green => (13, 188, 121),
        Color::Yellow => (229, 229, 16),
        Color::Blue => (36, 114, 200),
        Color::Magenta => (188, 63, 188),
        Color::Cyan => (17, 168, 205),
        Color::Gray => (229, 229, 229),
        Color::DarkGray => (102, 102, 102),
        Color::LightRed => (241, 76, 76),
        Color::LightGreen => (35, 209, 139),
        Color::LightYellow => (245, 245, 67),
        Color::LightBlue => (59, 142, 234),
        Color::LightMagenta => (214, 112, 214),
        Color::LightCyan => (41, 184, 219),
        Color::White => (255, 255, 255),
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Indexed(i) => indexed_to_rgb(i),
    };
    Some(format!("#{:02x}{:02x}{:02x}", rgb.0, rgb.1, rgb.2))
}

/// Minimal xterm 256-color → RGB. Covers the 16 base + 6×6×6 cube +
/// grayscale ramp.
fn indexed_to_rgb(i: u8) -> (u8, u8, u8) {
    if i < 16 {
        const BASIC: [(u8, u8, u8); 16] = [
            (0, 0, 0), (128, 0, 0), (0, 128, 0), (128, 128, 0),
            (0, 0, 128), (128, 0, 128), (0, 128, 128), (192, 192, 192),
            (128, 128, 128), (255, 0, 0), (0, 255, 0), (255, 255, 0),
            (0, 0, 255), (255, 0, 255), (0, 255, 255), (255, 255, 255),
        ];
        BASIC[i as usize]
    } else if i < 232 {
        let i = i - 16;
        let r = i / 36;
        let g = (i % 36) / 6;
        let b = i % 6;
        let scale = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
        (scale(r), scale(g), scale(b))
    } else {
        let v = 8 + (i - 232) * 10;
        (v, v, v)
    }
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            _ => out.push(c),
        }
    }
    out
}
