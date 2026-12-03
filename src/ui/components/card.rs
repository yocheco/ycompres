use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Block, Widget},
};

use crate::ui::{Component, theme};

/// Recuadro con título que envuelve a otro componente.
pub struct Card<'a, C> {
    title: &'a str,
    child: C,
    border: Style,
}

impl<'a, C: Component> Card<'a, C> {
    pub fn new(title: &'a str, child: C) -> Self {
        Self {
            title,
            child,
            border: theme::BORDER,
        }
    }

    /// Cambia el estilo del borde.
    pub fn border(mut self, style: Style) -> Self {
        self.border = style;
        self
    }
}

impl<C: Component> Component for Card<'_, C> {
    fn height(&self) -> u16 {
        self.child.height().saturating_add(2) // +2 por los bordes
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(format!(" {} ", self.title))
            .border_style(self.border);
        let inner = block.inner(area);

        block.render(area, buf);
        self.child.render(inner, buf);
    }
}
