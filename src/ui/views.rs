//! Vistas: componen componentes a partir de los datos del programa.

use ratatui::{style::Style, text::Line};

use super::{
    Component,
    components::{
        Card, Checklist, ErrorMessage, Field, FieldState, Popup, Row, Stack, Text, TextInput,
    },
    theme,
};
use crate::{
    destination::{Conflict, DestinationForm},
    scan::PngFile,
    selection::Selection,
    settings::{self, Mode, Settings, SettingsForm},
};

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

/// Campos de la compresión, con una ayuda del campo actual.
pub fn settings(form: &SettingsForm, files: usize) -> impl Component + '_ {
    let values = form.settings();
    let fields = settings::Field::ALL
        .into_iter()
        .fold(Stack::new(), |stack, field| {
            let (label, value) = match field {
                settings::Field::Mode => ("Modo", mode_name(values.mode).to_owned()),
                settings::Field::Quality => ("Calidad", values.quality.to_string()),
                settings::Field::AlphaQuality => {
                    ("Calidad alpha", values.alpha_quality.to_string())
                }
                settings::Field::Effort => ("Esfuerzo", values.effort.to_string()),
            };
            let state = if field == form.field() {
                FieldState::Focused
            } else if form.is_enabled(field) {
                FieldState::Normal
            } else {
                FieldState::Disabled
            };
            stack.child(Field::new(label, value, state))
        });
    let help = match form.field() {
        settings::Field::Mode => "Sin pérdida conserva los píxeles visibles; suele pesar más",
        settings::Field::Quality => "Más alta: mejor imagen y, en general, más peso",
        settings::Field::AlphaQuality => "Calidad de la transparencia",
        settings::Field::Effort => "Más alto: más lento y, en general, menos peso",
    };
    let plural = if files == 1 { "" } else { "s" };

    Card::new(
        format!("configuración · {files} archivo{plural}"),
        fields
            .child(Text::new(""))
            .child(Text::new(help).style(theme::MUTED)),
    )
    .footer("↑↓ campo · ←→ valor · Enter seguir · Esc volver")
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Lossy => "Con pérdida",
        Mode::Lossless => "Sin pérdida",
    }
}

/// Carpeta donde se guardan los WebP.
pub fn destination(form: &DestinationForm) -> impl Component + '_ {
    let message = match form.error() {
        Some(error) => Text::new(error).style(theme::ERROR),
        None => Text::new("Si no existe, se crea al comprimir").style(theme::MUTED),
    };
    let content = Stack::new()
        .child(Text::new("Carpeta donde se guardan los WebP:").style(Style::new()))
        .child(TextInput::new(form.input(), form.cursor()))
        .child(Text::new(""))
        .child(message);

    Card::new("destino", content).footer("Escribe para editar · Enter seguir · Esc volver")
}

/// Aviso centrado para elegir qué hacer con los WebP que ya existen.
pub fn conflict(conflict: &Conflict) -> impl Component + '_ {
    const MAX_NAMES: usize = 3;

    let count = conflict.existing.len();
    let (title, question, no, yes) = if count == 1 {
        (
            "ya existe 1 archivo WebP".to_owned(),
            "¿Quieres reemplazarlo?",
            "No, conservarlo y omitir ese PNG",
            "Sí, borrar el anterior y reemplazarlo",
        )
    } else {
        (
            format!("ya existen {count} archivos WebP"),
            "¿Quieres reemplazarlos?",
            "No, conservarlos y omitir esos PNG",
            "Sí, borrar los anteriores y reemplazarlos",
        )
    };
    let option = |label: &str, selected: bool| {
        if selected {
            Text::new(format!("> {label}"))
        } else {
            Text::new(format!("  {label}")).style(Style::new())
        }
    };

    // Las opciones van primero para que se vean en terminales bajas.
    let mut content = Stack::new()
        .child(Text::new(question).style(Style::new()))
        .child(option(no, !conflict.replace))
        .child(option(yes, conflict.replace))
        .child(Text::new(""));
    for name in conflict.existing.iter().take(MAX_NAMES) {
        content = content.child(Text::new(name).style(theme::MUTED));
    }
    if count > MAX_NAMES {
        let more = format!("y {} más", count - MAX_NAMES);
        content = content.child(Text::new(more).style(theme::MUTED));
    }

    let card = Card::new(title, content)
        .border(theme::WARNING)
        .footer("↑↓ elegir · Enter aceptar · Esc volver");
    Popup::new(card, 50)
}

/// Archivos elegidos y configuración, para dejarlos en el historial de la terminal.
pub fn selected<'a>(
    files: &[&'a PngFile],
    settings: &Settings,
    destination: &DestinationForm,
) -> impl Component + 'a {
    let list = files.iter().fold(Stack::new(), |stack, file| {
        stack.child(Text::new(&file.name))
    });

    let config = Text::new(describe(settings)).style(theme::MUTED);
    let existing = if destination.replace() {
        " · reemplaza los existentes"
    } else {
        ""
    };
    let output = format!("Destino: {}{existing}", destination.dir().display());
    let output = Text::new(output).style(theme::MUTED);

    Card::new(
        format!("seleccionados: {}", files.len()),
        list.child(config).child(output),
    )
}

pub fn error<'a>(message: &'a str, example: &'a str) -> impl Component + 'a {
    Card::new("error", ErrorMessage::new(message, example)).border(theme::ERROR)
}

/// Configuración en una línea, solo con lo que se aplica.
fn describe(settings: &Settings) -> String {
    let mode = mode_name(settings.mode);
    let effort = settings.effort;
    match settings.mode {
        Mode::Lossy => format!(
            "{mode} · calidad {} · alpha {} · esfuerzo {effort}",
            settings.quality, settings.alpha_quality
        ),
        Mode::Lossless => format!("{mode} · esfuerzo {effort}"),
    }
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
            draw(
                &selected(&files, &Settings::default(), &DestinationForm::default()),
                53,
                6
            ),
            [
                "┌ seleccionados: 2 ─────────────────────────────────┐",
                "│banner.png                                         │",
                "│logo.png                                           │",
                "│Con pérdida · calidad 80 · alpha 100 · esfuerzo 4  │",
                "│Destino: webp                                      │",
                "└───────────────────────────────────────────────────┘",
            ]
        );
    }

    #[test]
    fn destination_muestra_la_carpeta_y_el_error() {
        let form = DestinationForm::default();
        let view = destination(&form);
        assert_eq!(
            draw(&view, 60, view.height()),
            [
                "┌ destino ─────────────────────────────────────────────────┐",
                "│Carpeta donde se guardan los WebP:                        │",
                "│webp                                                      │",
                "│                                                          │",
                "│Si no existe, se crea al comprimir                        │",
                "└ Escribe para editar · Enter seguir · Esc volver ─────────┘",
            ]
        );

        let mut form = DestinationForm::new("");
        form.handle_key(KeyCode::Enter.into(), &[]);
        let rows = draw(&destination(&form), 60, 6);
        assert!(rows[4].contains("Escribe una carpeta"), "{}", rows[4]);
    }

    #[test]
    fn conflict_pregunta_y_resume_los_nombres() {
        let data = Conflict {
            existing: ["a.webp", "b.webp", "c.webp", "d.webp", "e.webp"]
                .map(String::from)
                .into(),
            replace: false,
        };
        let view = conflict(&data);
        assert_eq!(
            draw(&view, 50, view.height()),
            [
                "┌ ya existen 5 archivos WebP ────────────────────┐",
                "│¿Quieres reemplazarlos?                         │",
                "│> No, conservarlos y omitir esos PNG            │",
                "│  Sí, borrar los anteriores y reemplazarlos     │",
                "│                                                │",
                "│a.webp                                          │",
                "│b.webp                                          │",
                "│c.webp                                          │",
                "│y 2 más                                         │",
                "└ ↑↓ elegir · Enter aceptar · Esc volver ────────┘",
            ]
        );
    }

    #[test]
    fn conflict_marca_la_opcion_elegida_y_usa_el_singular() {
        let data = Conflict {
            existing: vec!["a.webp".into()],
            replace: true,
        };
        let rows = draw(&conflict(&data), 50, 7);

        assert!(
            rows[0].contains("ya existe 1 archivo WebP ─"),
            "{}",
            rows[0]
        );
        assert!(rows[1].contains("¿Quieres reemplazarlo?"), "{}", rows[1]);
        assert!(rows[3].contains("> Sí, "), "{}", rows[3]);
    }

    #[test]
    fn describe_omite_lo_que_no_se_aplica_sin_perdida() {
        let settings = Settings {
            mode: Mode::Lossless,
            ..Settings::default()
        };
        assert_eq!(describe(&settings), "Sin pérdida · esfuerzo 4");
    }

    #[test]
    fn settings_muestra_los_campos_y_la_ayuda_del_actual() {
        let mut form = SettingsForm::default();
        form.handle_key(KeyCode::Down.into());
        let view = super::settings(&form, 2);

        assert_eq!(
            draw(&view, 60, view.height()),
            [
                "┌ configuración · 2 archivos ──────────────────────────────┐",
                "│  Modo              Con pérdida                           │",
                "│> Calidad         ‹ 80 ›                                  │",
                "│  Calidad alpha     100                                   │",
                "│  Esfuerzo          4                                     │",
                "│                                                          │",
                "│Más alta: mejor imagen y, en general, más peso            │",
                "└ ↑↓ campo · ←→ valor · Enter seguir · Esc volver ─────────┘",
            ]
        );
    }

    #[test]
    fn settings_sin_perdida_no_muestra_calidad_ni_alpha() {
        let mut form = SettingsForm::default();
        form.handle_key(KeyCode::Right.into());
        let rows = draw(&super::settings(&form, 1), 60, 8);

        assert!(rows[0].contains("· 1 archivo ─"), "{}", rows[0]);
        assert!(rows[1].contains("‹ Sin pérdida ›"), "{}", rows[1]);
        assert!(rows[2].contains("Calidad           —"), "{}", rows[2]);
        assert!(rows[3].contains("Calidad alpha     —"), "{}", rows[3]);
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
