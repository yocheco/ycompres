use std::borrow::Cow;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Widget,
};

use crate::ui::{Component, theme};

/// Texto que salta de línea por palabras; resaltado si no se indica otro estilo.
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
    fn height(&self, width: u16) -> u16 {
        u16::try_from(wrap(&self.content, width).len()).unwrap_or(u16::MAX)
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        for (row, line) in area.rows().zip(wrap(&self.content, area.width)) {
            Line::styled(line, self.style).render(row, buf);
        }
    }
}

/// Parte el texto en líneas de hasta `width` columnas, por palabras.
///
/// Respeta los saltos de línea y repite la sangría inicial en cada línea.
pub fn wrap(text: &str, width: u16) -> Vec<String> {
    let mut lines = Vec::new();

    for source in text.split('\n') {
        let content = source.trim_start_matches(' ');
        let indent = &source[..source.len() - content.len()];
        // Siempre cabe al menos un carácter por línea.
        let room = usize::from(width).saturating_sub(indent.len()).max(1);

        let mut line = String::new();
        let mut used = 0;
        for word in content.split(' ').filter(|word| !word.is_empty()) {
            let word_width = columns(word);
            if used > 0 && used + 1 + word_width <= room {
                line.push(' ');
                used += 1;
            } else if used > 0 {
                lines.push(format!("{indent}{line}"));
                line.clear();
                used = 0;
            }
            // Una palabra más larga que la línea se corta donde haga falta.
            for c in word.chars() {
                let c_width = columns(c.encode_utf8(&mut [0; 4]));
                if used > 0 && used + c_width > room {
                    lines.push(format!("{indent}{line}"));
                    line.clear();
                    used = 0;
                }
                line.push(c);
                used += c_width;
            }
        }
        lines.push(format!("{indent}{line}"));
    }
    lines
}

fn columns(text: &str) -> usize {
    Span::raw(text).width()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing::draw;

    #[test]
    fn wrap_parte_por_palabras() {
        assert_eq!(wrap("uno dos tres", 7), ["uno dos", "tres"]);
        assert_eq!(wrap("uno dos tres", 20), ["uno dos tres"]);
        assert_eq!(wrap("", 5), [""]);
    }

    #[test]
    fn wrap_corta_las_palabras_mas_largas_que_el_ancho() {
        assert_eq!(wrap("abcdefgh ij", 3), ["abc", "def", "gh", "ij"]);
    }

    #[test]
    fn wrap_respeta_los_saltos_y_la_sangria() {
        assert_eq!(wrap("a\n\nb", 5), ["a", "", "b"]);
        assert_eq!(wrap("  uno dos", 6), ["  uno", "  dos"]);
    }

    #[test]
    fn wrap_mide_en_columnas_no_en_bytes() {
        assert_eq!(wrap("año ñu", 3), ["año", "ñu"]);
        assert_eq!(wrap("日本語", 4), ["日本", "語"]);
    }

    #[test]
    fn wrap_con_ancho_minimo_no_se_cuelga() {
        assert_eq!(wrap("ab", 0), ["a", "b"]);
        assert_eq!(wrap("    ab", 2), ["    a", "    b"]);
    }

    #[test]
    fn el_texto_largo_salta_de_linea() {
        let text = Text::new("uno dos tres");
        assert_eq!(text.height(7), 2);
        assert_eq!(draw(&text, 7, 2), ["uno dos", "tres   "]);
    }
}
