use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
    widgets::Widget,
};

use crate::ui::{Component, theme};

/// Línea de saludo con el nombre resaltado.
pub struct Greeting<'a> {
    name: &'a str,
}

impl<'a> Greeting<'a> {
    pub fn new(name: &'a str) -> Self {
        Self { name }
    }
}

impl Component for Greeting<'_> {
    fn height(&self) -> u16 {
        1
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        Line::from(vec![
            Span::raw("Hello "),
            Span::styled(self.name, theme::HIGHLIGHT),
            Span::raw("!"),
        ])
        .render(area, buf);
    }
}
