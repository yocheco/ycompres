use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::Line,
    widgets::{Block, Widget},
};

use crate::ui::{Component, theme};

/// Recuadro con título que envuelve a otro componente.
pub struct Card<'a, C> {
    title: Line<'a>,
    footer: Line<'a>,
    child: C,
    border: Style,
}

impl<'a, C: Component> Card<'a, C> {
    pub fn new(title: impl Into<Line<'a>>, child: C) -> Self {
        Self {
            title: title.into(),
            footer: Line::default(),
            child,
            border: theme::BORDER,
        }
    }

    /// Texto sobre el borde inferior.
    pub fn footer(mut self, footer: impl Into<Line<'a>>) -> Self {
        self.footer = footer.into();
        self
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
        let mut block = Block::bordered()
            .title(padded(&self.title))
            .border_style(self.border);
        if self.footer.width() > 0 {
            block = block.title_bottom(padded(&self.footer));
        }
        let inner = block.inner(area);

        block.render(area, buf);
        self.child.render(inner, buf);
    }
}

/// Separa el texto del borde con un espacio a cada lado.
fn padded<'a>(line: &Line<'a>) -> Line<'a> {
    let mut line = line.clone();
    line.spans.insert(0, " ".into());
    line.spans.push(" ".into());
    line
}
