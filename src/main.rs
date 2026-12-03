use std::{
    io::{self, IsTerminal},
    path::Path,
    process::ExitCode,
};

use clap::Parser;
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event},
    layout::Rect,
};
use ycompres::{
    app::{App, Outcome, Screen},
    scan,
    ui::{self, Component},
};

const EXAMPLE: &str = "cd mis-imagenes && ycompres";

/// Comprime imágenes PNG a WebP desde la terminal
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {}

fn main() -> ExitCode {
    Args::try_parse().unwrap_or_else(|error| exit_with_error(&error));

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            if !can_use_ui() || ui::eprint(&ui::views::error(&message, EXAMPLE)).is_err() {
                eprintln!("Error: {message}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let files = scan::find_pngs(Path::new("."))
        .map_err(|error| format!("No se pudo leer esta carpeta: {error}"))?;
    if files.is_empty() {
        return Err("No hay archivos PNG en esta carpeta".into());
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("ycompres necesita una terminal interactiva".into());
    }

    let mut app = App::new(files);
    let terminal_error = |error| format!("Falló la terminal: {error}");

    // try_init también restaura la terminal si hay un panic.
    let mut terminal = ratatui::try_init().map_err(terminal_error)?;
    let result = run_app(&mut terminal, &mut app);
    ratatui::restore();

    if result.map_err(terminal_error)? {
        let files: Vec<_> = app.selection.selected().collect();
        ui::print(&ui::views::selected(
            &files,
            app.settings.settings(),
            &app.destination,
        ))
        .map_err(terminal_error)?;
    }
    Ok(())
}

/// Recorre las pantallas; devuelve `true` si se completan y `false` si se sale.
fn run_app(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<bool> {
    loop {
        terminal.draw(|frame| match app.screen {
            Screen::Selection => draw(frame, &ui::views::selection(&app.selection)),
            Screen::Settings => {
                let files = app.selection.selected().count();
                draw(frame, &ui::views::settings(&app.settings, files));
            }
            Screen::Destination => {
                draw(frame, &ui::views::destination(&app.destination));
                if let Some(conflict) = app.destination.conflict() {
                    // Se centra en toda la pantalla, sobre la vista.
                    ui::views::conflict(conflict).render(frame.area(), frame.buffer_mut());
                }
            }
        })?;

        // Los demás eventos, como cambiar el tamaño, solo redibujan.
        if let Event::Key(key) = event::read()?
            && key.is_press()
        {
            match app.handle_key(key) {
                Outcome::Continue => {}
                Outcome::Finish => return Ok(true),
                Outcome::Quit => return Ok(false),
            }
        }
    }
}

/// Dibuja la vista arriba, con el alto que necesita o el que haya.
fn draw(frame: &mut Frame, view: &impl Component) {
    let area = Rect {
        height: view.height().min(frame.area().height),
        ..frame.area()
    };
    view.render(area, frame.buffer_mut());
}

/// ratatui consulta el cursor por stdout, así que ambos deben ser terminales.
fn can_use_ui() -> bool {
    io::stdout().is_terminal() && io::stderr().is_terminal()
}

/// Muestra el error de argumentos y termina con el código de salida de clap.
fn exit_with_error(error: &clap::Error) -> ! {
    // --help y --version también llegan como "error", pero van a stdout.
    let use_ui = error.use_stderr() && can_use_ui();

    if !use_ui || ui::eprint(&ui::views::error(&error_message(error), EXAMPLE)).is_err() {
        error.exit();
    }
    std::process::exit(error.exit_code())
}

/// Primer párrafo del mensaje de clap, sin el prefijo.
fn error_message(error: &clap::Error) -> String {
    let text = error.to_string();
    let first = text.split("\n\n").next().unwrap_or_default();
    first.trim_start_matches("error: ").trim_end().to_owned()
}
