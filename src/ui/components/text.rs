use std::borrow::Cow;

use ratatui::{buffer::Buffer, layout::Rect, style::Style, text::Line, widgets::Widget};

use crate::ui::{Component, theme};

/// Línea de texto, resaltada si no se indica otro estilo.
pub struct Text<'a> {
    content: Cow<'a, str>,
    style: Style,
}

impl<'a> Text<'a> {
    pub fn new(content: impl Into<Cow<'a, str>>) -> Self {
        Self {
            content: content.into(),
            style: theme::HIGHLIGHT,
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

impl Component for Text<'_> {
    fn height(&self) -> u16 {
        1
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        Line::styled(&*self.content, self.style).render(area, buf);
    }
}
