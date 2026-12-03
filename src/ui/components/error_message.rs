use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use super::text::wrap;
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

    fn lines(&self, width: u16) -> Vec<Line<'a>> {
        let mut lines: Vec<Line> = wrap(self.message, width)
            .into_iter()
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
    fn height(&self, width: u16) -> u16 {
        u16::try_from(self.lines(width).len()).unwrap_or(u16::MAX)
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(self.lines(area.width)).render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing::draw;

    #[test]
    fn muestra_el_mensaje_partido_y_el_ejemplo() {
        let message = ErrorMessage::new("falta una carpeta", "ycompres");

        assert_eq!(message.height(10), 4);
        assert_eq!(
            draw(&message, 17, 4),
            [
                "falta una carpeta",
                "                 ",
                "Ejemplo: ycompres",
                "                 ",
            ]
        );
    }
}
