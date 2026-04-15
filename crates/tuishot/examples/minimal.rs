//! Minimal end-to-end example: two screens, rendered to SVG, written under
//! `target/tuishot-example/`.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph, Widget},
};
use tuishot::Tuishot;

#[derive(Tuishot)]
#[tuishot(output = "examples/out", size = "60x10")]
enum Demo {
    #[tuishot(name = "hello", description = "Minimal hello world")]
    Hello,

    #[tuishot(name = "styled", description = "Bold + colored text")]
    Styled,
}

// The derive generates a per-enum `DemoRender` trait and a blanket `Capture`
// impl that forwards to it. You implement just the render logic.
impl DemoRender for Demo {
    fn render(&self, buf: &mut Buffer, area: Rect) {
        match self {
            Demo::Hello => {
                let p = Paragraph::new(Line::from("Hello, tuishot!"))
                    .block(Block::default().borders(Borders::ALL).title(" demo "));
                p.render(area, buf);
            }
            Demo::Styled => {
                let p = Paragraph::new(Line::from(vec![
                    ratatui::text::Span::styled(
                        "OK ",
                        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                    ),
                    ratatui::text::Span::styled(
                        "everything is fine",
                        Style::default().fg(Color::Gray),
                    ),
                ]))
                .block(Block::default().borders(Borders::ALL).title(" styled "));
                p.render(area, buf);
            }
        }
    }
}

fn main() {
    Demo::update_all().expect("capture");
    println!("wrote {} screens", Demo::all_screens().len());
}
