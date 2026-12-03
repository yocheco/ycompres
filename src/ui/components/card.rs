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
    fn height(&self, width: u16) -> u16 {
        self.child.height(width.saturating_sub(2)).saturating_add(2) // +2 por los bordes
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing::draw;

    use crate::ui::components::Text;

    #[test]
    fn dibuja_el_borde_el_titulo_y_el_pie() {
        let card = Card::new("t", Text::new("hola")).footer("pie");
        assert_eq!(card.height(10), 3);
        assert_eq!(
            draw(&card, 10, 3),
            ["┌ t ─────┐", "│hola    │", "└ pie ───┘"]
        );
    }

    #[test]
    fn el_alto_cuenta_el_texto_partido_por_el_borde() {
        // Dentro quedan 5 columnas: "uno dos" ocupa dos líneas.
        assert_eq!(Card::new("t", Text::new("uno dos")).height(7), 4);
    }

    #[test]
    fn un_area_pequena_no_provoca_panic() {
        for width in 0..4 {
            for height in 0..4 {
                draw(&Card::new("título", Text::new("x")), width, height);
            }
        }
    }
}
