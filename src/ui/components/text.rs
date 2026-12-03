use ratatui::{buffer::Buffer, layout::Rect, text::Line, widgets::Widget};

use crate::ui::{Component, theme};

/// Línea de texto resaltada.
pub struct Text<'a> {
    content: &'a str,
}

impl<'a> Text<'a> {
    pub fn new(content: &'a str) -> Self {
        Self { content }
    }
}

impl Component for Text<'_> {
    fn height(&self) -> u16 {
        1
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        Line::styled(self.content, theme::HIGHLIGHT).render(area, buf);
    }
}
