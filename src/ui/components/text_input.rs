use ratatui::{buffer::Buffer, layout::Rect, style::Modifier, text::Line, widgets::Widget};

use crate::ui::{Component, theme};

/// Campo de texto de una línea; se desplaza para mantener visible el cursor.
pub struct TextInput<'a> {
    value: &'a str,
    /// Posición en caracteres.
    cursor: usize,
}

impl<'a> TextInput<'a> {
    pub fn new(value: &'a str, cursor: usize) -> Self {
        Self { value, cursor }
    }
}

impl Component for TextInput<'_> {
    fn height(&self, _width: u16) -> u16 {
        1
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }

        let split = self
            .value
            .char_indices()
            .nth(self.cursor)
            .map_or(self.value.len(), |(index, _)| index);
        let (mut before, after) = self.value.split_at(split);

        // Quita texto por la izquierda hasta que quepa el cursor.
        while Line::raw(before).width() >= usize::from(area.width) {
            let mut chars = before.chars();
            chars.next();
            before = chars.as_str();
        }

        let cursor_x = area.x + Line::raw(before).width() as u16;
        Line::styled(format!("{before}{after}"), theme::HIGHLIGHT).render(area, buf);
        buf[(cursor_x, area.y)].modifier.insert(Modifier::REVERSED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing::draw;

    fn cursor_x(value: &str, cursor: usize, width: u16) -> Option<u16> {
        let mut buf = Buffer::empty(Rect::new(0, 0, width, 1));
        TextInput::new(value, cursor).render(buf.area, &mut buf);
        (0..width).find(|x| buf[(*x, 0)].modifier.contains(Modifier::REVERSED))
    }

    #[test]
    fn muestra_el_texto_y_el_cursor() {
        assert_eq!(draw(&TextInput::new("webp", 4), 6, 1), ["webp  "]);
        assert_eq!(cursor_x("webp", 4, 6), Some(4));
        assert_eq!(cursor_x("webp", 0, 6), Some(0));
        assert_eq!(cursor_x("", 0, 6), Some(0));
    }

    #[test]
    fn un_texto_largo_se_desplaza_hasta_el_cursor() {
        assert_eq!(draw(&TextInput::new("abcdefgh", 8), 4, 1), ["fgh "]);
        assert_eq!(cursor_x("abcdefgh", 8, 4), Some(3));
        assert_eq!(draw(&TextInput::new("abcdefgh", 0), 4, 1), ["abcd"]);
    }

    #[test]
    fn un_area_vacia_no_provoca_panic() {
        draw(&TextInput::new("abc", 3), 0, 1);
        draw(&TextInput::new("abc", 3), 3, 0);
    }
}
