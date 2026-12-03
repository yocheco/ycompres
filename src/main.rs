use std::{
    io::{self, IsTerminal},
    path::Path,
    process::ExitCode,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread,
    time::Duration,
};

use clap::Parser;
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event},
    layout::Rect,
};
use ycompres::{
    app::{App, Outcome, Screen, is_ctrl_c},
    job::{self, Job, Progress},
    scan,
    ui::{self, Component},
};

const EXAMPLE: &str = "cd mis-imagenes && ycompres";

/// Comprime imágenes PNG a WebP desde la terminal
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {}

/// Código de salida habitual tras `Ctrl+C`.
const CANCELLED: u8 = 130;

fn main() -> ExitCode {
    Args::try_parse().unwrap_or_else(|error| exit_with_error(&error));

    run().unwrap_or_else(|message| {
        if !can_use_ui() || ui::eprint(&ui::views::error(&message, EXAMPLE)).is_err() {
            eprintln!("Error: {message}");
        }
        ExitCode::FAILURE
    })
}

fn run() -> Result<ExitCode, String> {
    let files = scan::find_pngs(Path::new("."))
        .map_err(|error| format!("No se pudo leer esta carpeta: {error}"))?;
    if files.is_empty() {
        return Err("No hay archivos PNG en esta carpeta".into());
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("ycompres necesita una terminal interactiva".into());
    }

    let terminal_error = |error| format!("Falló la terminal: {error}");

    // try_init también restaura la terminal si hay un panic.
    let mut terminal = ratatui::try_init().map_err(terminal_error)?;
    let result = run_ui(&mut terminal, App::new(files));
    ratatui::restore();

    let Some((job, progress)) = result.map_err(terminal_error)? else {
        return Ok(ExitCode::SUCCESS);
    };
    // Los archivos ya están guardados: un fallo al dibujar no es un error.
    if ui::print(&ui::views::summary(&progress, &job)).is_err() {
        println!("Procesados: {}", progress.reports.len());
    }

    Ok(if progress.reports.len() < progress.total {
        ExitCode::from(CANCELLED)
    } else if progress.has_failures() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

/// Pantallas y compresión; devuelve `None` si se sale antes de empezar.
fn run_ui(terminal: &mut DefaultTerminal, mut app: App) -> io::Result<Option<(Job, Progress)>> {
    if !run_app(terminal, &mut app)? {
        return Ok(None);
    }
    let job = app.job();
    let progress = compress(terminal, &job)?;
    Ok(Some((job, progress)))
}

/// Comprime en otro hilo mientras la pantalla sigue respondiendo.
fn compress(terminal: &mut DefaultTerminal, job: &Job) -> io::Result<Progress> {
    let cancelled = &AtomicBool::new(false);
    let (sender, receiver) = mpsc::channel();

    thread::scope(|scope| {
        scope.spawn(move || {
            job::run(job, cancelled, |event| {
                // Si la pantalla falló, nadie escucha y el lote ya está cancelado.
                let _ = sender.send(event);
            });
        });

        let result = watch(terminal, &receiver, cancelled, job.files.len());
        // Si la pantalla falla, no sigue con los demás archivos.
        cancelled.store(true, Ordering::Relaxed);
        result
    })
}

fn watch(
    terminal: &mut DefaultTerminal,
    receiver: &Receiver<job::Event>,
    cancelled: &AtomicBool,
    total: usize,
) -> io::Result<Progress> {
    let mut progress = Progress::new(total);

    while !progress.done {
        terminal.draw(|frame| {
            let cancelling = cancelled.load(Ordering::Relaxed);
            draw(frame, &ui::views::progress(&progress, cancelling));
        })?;

        match receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(event) => progress.apply(event),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                return Err(io::Error::other("la compresión se detuvo"));
            }
        }
        while event::poll(Duration::ZERO)? {
            if let Event::Key(key) = event::read()?
                && is_ctrl_c(key)
            {
                cancelled.store(true, Ordering::Relaxed);
            }
        }
    }
    Ok(progress)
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
        height: view.height(frame.area().width).min(frame.area().height),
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
