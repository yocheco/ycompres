use std::borrow::Cow;

use ratatui::{buffer::Buffer, layout::Rect, style::Style, text::Line, widgets::Widget};

use crate::ui::Component;

/// Línea con un texto a la izquierda y un detalle a la derecha.
pub struct Entry<'a> {
    label: Cow<'a, str>,
    detail: Cow<'a, str>,
    style: Style,
}

impl<'a> Entry<'a> {
    pub fn new(label: impl Into<Cow<'a, str>>, detail: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            detail: detail.into(),
            style: Style::new(),
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

impl Component for Entry<'_> {
    fn height(&self, _width: u16) -> u16 {
        1
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let detail = Line::styled(&*self.detail, self.style).right_aligned();

        // El detalle tiene prioridad; el texto usa lo que sobra.
        let detail_width = u16::try_from(detail.width()).unwrap_or(u16::MAX);
        let label_area = Rect {
            width: area.width.saturating_sub(detail_width.saturating_add(1)),
            ..area
        };
        detail.render(area, buf);
        Line::styled(&*self.label, self.style).render(label_area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing::draw;

    #[test]
    fn el_detalle_va_a_la_derecha_y_tiene_prioridad() {
        assert_eq!(
            draw(&Entry::new("nombre", "1 KB"), 14, 1),
            ["nombre    1 KB"]
        );
        assert_eq!(draw(&Entry::new("nombre", "1 KB"), 8, 1), ["nom 1 KB"]);
    }

    #[test]
    fn un_area_pequena_no_provoca_panic() {
        for width in 0..6 {
            draw(&Entry::new("nombre", "1 KB"), width, 1);
        }
    }
}
