use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::ui::{Component, theme};

/// Mensaje de error seguido de un ejemplo de uso correcto.
pub struct ErrorMessage<'a> {
    message: &'a str,
    example: &'a str,
}

impl<'a> ErrorMessage<'a> {
    pub fn new(message: &'a str, example: &'a str) -> Self {
        Self { message, example }
    }

    fn lines(&self) -> Vec<Line<'a>> {
        let mut lines: Vec<Line> = self
            .message
            .lines()
            .map(|line| Line::styled(line, theme::ERROR))
            .collect();
        lines.push(Line::default());
        lines.push(Line::from(vec![
            Span::raw("Ejemplo: "),
            Span::styled(self.example, theme::HIGHLIGHT),
        ]));
        lines
    }
}

impl Component for ErrorMessage<'_> {
    fn height(&self) -> u16 {
        u16::try_from(self.lines().len()).unwrap_or(u16::MAX)
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(self.lines()).render(area, buf);
    }
}
