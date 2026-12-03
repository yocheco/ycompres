use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Clear, Widget},
};

use crate::ui::Component;

/// Centra a su hijo en el área y borra lo que haya debajo.
pub struct Popup<C> {
    child: C,
    width: u16,
}

impl<C: Component> Popup<C> {
    pub fn new(child: C, width: u16) -> Self {
        Self { child, width }
    }
}

impl<C: Component> Component for Popup<C> {
    fn height(&self, width: u16) -> u16 {
        self.child.height(width.min(self.width))
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let width = self.width.min(area.width);
        let height = self.height(width).min(area.height);
        let area = Rect {
            x: area.x + (area.width - width) / 2,
            y: area.y + (area.height - height) / 2,
            width,
            height,
        };

        Clear.render(area, buf);
        self.child.render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::Text;

    #[test]
    fn se_centra_y_tapa_el_fondo() {
        let mut buf = Buffer::with_lines(["......", "......", "......"]);
        Popup::new(Text::new("ab"), 4).render(buf.area, &mut buf);

        let symbols: String = buf.content.iter().map(|cell| cell.symbol()).collect();
        assert_eq!(symbols, ["......", ".ab  .", "......"].concat());
    }

    #[test]
    fn se_recorta_si_no_cabe() {
        let mut buf = Buffer::with_lines(["..."]);
        Popup::new(Text::new("abcdef"), 40).render(buf.area, &mut buf);

        assert_eq!(buf[(2, 0)].symbol(), "c");
    }
}
