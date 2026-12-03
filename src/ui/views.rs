//! Vistas: componen componentes a partir de los datos del programa.

use super::{
    Component,
    components::{Card, ErrorMessage, Stack, Text},
    theme,
};

pub fn welcome(message: &str) -> impl Component + '_ {
    let content = Stack::new()
        .child(Text::new(message))
        .child(Text::new("Pronto: PNG a WebP"));

    Card::new("ycompres", content)
}

pub fn error<'a>(message: &'a str, example: &'a str) -> impl Component + 'a {
    Card::new("error", ErrorMessage::new(message, example)).border(theme::ERROR)
}

#[cfg(test)]
mod tests {
    use ratatui::{buffer::Buffer, layout::Rect, style::Style};

    use super::*;

    #[test]
    fn welcome_se_dibuja_dentro_de_la_tarjeta() {
        let view = welcome("Hola");
        let area = Rect::new(0, 0, 20, view.height());
        let mut buf = Buffer::empty(area);

        view.render(area, &mut buf);
        buf.set_style(area, Style::reset());

        let mut expected = Buffer::with_lines([
            "┌ ycompres ────────┐",
            "│Hola              │",
            "│Pronto: PNG a WebP│",
            "└──────────────────┘",
        ]);
        expected.set_style(area, Style::reset());
        assert_eq!(buf, expected);
    }

    #[test]
    fn error_muestra_el_mensaje_y_el_ejemplo() {
        let view = error("Falta --name", "ycompres -n Ana");
        let area = Rect::new(0, 0, 26, view.height());
        let mut buf = Buffer::empty(area);

        view.render(area, &mut buf);
        buf.set_style(area, Style::reset());

        let mut expected = Buffer::with_lines([
            "┌ error ─────────────────┐",
            "│Falta --name            │",
            "│                        │",
            "│Ejemplo: ycompres -n Ana│",
            "└────────────────────────┘",
        ]);
        expected.set_style(area, Style::reset());
        assert_eq!(buf, expected);
    }
}
