use ratatui::{buffer::Buffer, layout::Rect, style::Style, text::Line, widgets::Widget};

use crate::ui::{Component, theme};

/// Fila de una [`Checklist`]: casilla, texto y un detalle a la derecha.
pub struct Row<'a> {
    pub checked: bool,
    pub label: &'a str,
    pub detail: String,
}

/// Lista con casillas que se desplaza para mantener visible el cursor.
pub struct Checklist<'a> {
    rows: Vec<Row<'a>>,
    cursor: usize,
}

impl<'a> Checklist<'a> {
    pub fn new(rows: Vec<Row<'a>>, cursor: usize) -> Self {
        Self { rows, cursor }
    }
}

impl Component for Checklist<'_> {
    fn height(&self) -> u16 {
        u16::try_from(self.rows.len()).unwrap_or(u16::MAX)
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let visible = usize::from(area.height);
        // Centra el cursor, salvo al principio y al final de la lista.
        let offset = self
            .cursor
            .saturating_sub(visible / 2)
            .min(self.rows.len().saturating_sub(visible));

        let rows = self.rows.iter().enumerate().skip(offset);
        for (line_area, (index, row)) in area.rows().zip(rows) {
            let style = match (index == self.cursor, row.checked) {
                (true, _) => theme::HIGHLIGHT,
                (false, true) => Style::new(),
                (false, false) => theme::MUTED,
            };
            let cursor = if index == self.cursor { '>' } else { ' ' };
            let check = if row.checked { 'x' } else { ' ' };
            let label = Line::styled(format!("{cursor} [{check}] {}", row.label), style);
            let detail = Line::styled(row.detail.as_str(), style).right_aligned();

            // El detalle tiene prioridad; el nombre usa lo que sobra.
            let detail_width = u16::try_from(detail.width()).unwrap_or(u16::MAX);
            let label_area = Rect {
                width: line_area
                    .width
                    .saturating_sub(detail_width.saturating_add(1)),
                ..line_area
            };
            detail.render(line_area, buf);
            label.render(label_area, buf);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing::draw;

    fn checklist(labels: &[&'static str], cursor: usize) -> Checklist<'static> {
        let rows = labels.iter().map(|label| Row {
            checked: *label != "b",
            label,
            detail: "1 KB".into(),
        });
        Checklist::new(rows.collect(), cursor)
    }

    #[test]
    fn muestra_el_cursor_la_casilla_y_el_detalle() {
        assert_eq!(
            draw(&checklist(&["a", "b"], 1), 16, 2),
            ["  [x] a     1 KB", "> [ ] b     1 KB"]
        );
    }

    #[test]
    fn se_desplaza_para_mantener_visible_el_cursor() {
        let labels = ["a", "b", "c", "d", "e"];

        assert_eq!(
            draw(&checklist(&labels, 4), 16, 3),
            ["  [x] c     1 KB", "  [x] d     1 KB", "> [x] e     1 KB"]
        );
        assert_eq!(draw(&checklist(&labels, 0), 16, 1), ["> [x] a     1 KB"]);
    }

    #[test]
    fn un_nombre_largo_no_tapa_el_detalle() {
        assert_eq!(
            draw(&checklist(&["nombre-muy-largo.png"], 0), 16, 1),
            ["> [x] nombr 1 KB"]
        );
    }

    #[test]
    fn un_area_muy_pequena_no_provoca_panic() {
        for width in 0..8 {
            for height in 0..3 {
                draw(&checklist(&["a", "b"], 1), width, height);
            }
        }
    }
}
