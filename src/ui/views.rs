//! Vistas: componen componentes a partir de los datos del programa.

use ratatui::text::Line;

use super::{
    Component,
    components::{Card, Checklist, ErrorMessage, Row, Stack, Text},
    theme,
};
use crate::{scan::PngFile, selection::Selection};

/// Lista de PNG con casillas.
pub fn selection(state: &Selection) -> impl Component + '_ {
    let rows = state.items().iter().map(|item| Row {
        checked: item.checked,
        label: &item.file.name,
        detail: format_size(item.file.size),
    });
    let title = format!(
        "ycompres · {} de {} seleccionados",
        state.selected().count(),
        state.items().len()
    );
    let footer = if state.empty_warning() {
        Line::styled("Marca al menos un archivo para continuar", theme::WARNING)
    } else {
        Line::from("↑↓ mover · espacio marcar · a todos · Enter · Esc salir")
    };

    Card::new(title, Checklist::new(rows.collect(), state.cursor())).footer(footer)
}

/// Archivos elegidos, para dejarlos en el historial de la terminal.
pub fn selected<'a>(files: &[&'a PngFile]) -> impl Component + 'a {
    let list = files.iter().fold(Stack::new(), |stack, file| {
        stack.child(Text::new(&file.name))
    });

    Card::new(format!("seleccionados: {}", files.len()), list)
}

pub fn error<'a>(message: &'a str, example: &'a str) -> impl Component + 'a {
    Card::new("error", ErrorMessage::new(message, example)).border(theme::ERROR)
}

/// Peso legible en unidades decimales: "850 B", "48 KB", "1.2 MB".
fn format_size(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} B"),
        // Desde 999 500 se redondearía a "1000 KB".
        1_000..999_500 => format!("{:.0} KB", bytes as f64 / 1e3),
        _ => format!("{:.1} MB", bytes as f64 / 1e6),
    }
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::KeyCode;

    use super::*;
    use crate::ui::testing::draw;

    fn state() -> Selection {
        let file = |name: &str, size| PngFile {
            path: name.into(),
            name: name.into(),
            size,
        };
        Selection::new(vec![
            file("banner.png", 1_200_000),
            file("logo.png", 48_000),
        ])
    }

    #[test]
    fn selection_muestra_los_archivos_y_cuantos_hay_marcados() {
        let mut state = state();
        state.handle_key(KeyCode::Char(' ').into());
        let view = selection(&state);

        assert_eq!(
            draw(&view, 60, view.height()),
            [
                "┌ ycompres · 1 de 2 seleccionados ─────────────────────────┐",
                "│> [ ] banner.png                                    1.2 MB│",
                "│  [x] logo.png                                       48 KB│",
                "└ ↑↓ mover · espacio marcar · a todos · Enter · Esc salir ─┘",
            ]
        );
    }

    #[test]
    fn selection_avisa_si_no_hay_nada_marcado() {
        let mut state = state();
        state.handle_key(KeyCode::Char('a').into());
        state.handle_key(KeyCode::Enter.into());

        let rows = draw(&selection(&state), 60, 4);
        assert!(rows[3].contains("Marca al menos un archivo"), "{}", rows[3]);
    }

    #[test]
    fn format_size_usa_unidades_decimales() {
        for (bytes, expected) in [
            (0, "0 B"),
            (999, "999 B"),
            (1_000, "1 KB"),
            (48_400, "48 KB"),
            (999_999, "1.0 MB"),
            (1_250_000, "1.2 MB"),
            (2_000_000_000, "2000.0 MB"),
        ] {
            assert_eq!(format_size(bytes), expected);
        }
    }

    #[test]
    fn selected_muestra_los_nombres() {
        let state = state();
        let files: Vec<_> = state.selected().collect();

        assert_eq!(
            draw(&selected(&files), 22, 4),
            [
                "┌ seleccionados: 2 ──┐",
                "│banner.png          │",
                "│logo.png            │",
                "└────────────────────┘",
            ]
        );
    }

    #[test]
    fn error_muestra_el_mensaje_y_el_ejemplo() {
        assert_eq!(
            draw(&error("Falta --name", "ycompres -n Ana"), 26, 5),
            [
                "┌ error ─────────────────┐",
                "│Falta --name            │",
                "│                        │",
                "│Ejemplo: ycompres -n Ana│",
                "└────────────────────────┘",
            ]
        );
    }
}
