//! Vistas: componen componentes a partir de los datos del programa.

use super::{
    Component,
    components::{Card, ErrorMessage, Greeting, Stack},
    theme,
};

pub fn greetings(name: &str, count: u8) -> impl Component + '_ {
    let list = (0..count).fold(Stack::new(), |stack, _| stack.child(Greeting::new(name)));

    Card::new("ycompres", list)
}

pub fn error<'a>(message: &'a str, example: &'a str) -> impl Component + 'a {
    Card::new("error", ErrorMessage::new(message, example)).border(theme::ERROR)
}

#[cfg(test)]
mod tests {
    use ratatui::{buffer::Buffer, layout::Rect, style::Style};

    use super::*;

    #[test]
    fn greetings_se_dibuja_dentro_de_la_tarjeta() {
        let view = greetings("Ana", 2);
        let area = Rect::new(0, 0, 14, view.height());
        let mut buf = Buffer::empty(area);

        view.render(area, &mut buf);
        buf.set_style(area, Style::reset());

        let mut expected = Buffer::with_lines([
            "┌ ycompres ──┐",
            "│Hello Ana!  │",
            "│Hello Ana!  │",
            "└────────────┘",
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
