mod ui;

use std::io::{self, IsTerminal};

use clap::Parser;

const EXAMPLE: &str = "ycompres";
const WELCOME: &str = concat!(
    "ycompres ",
    env!("CARGO_PKG_VERSION"),
    " instalado correctamente"
);

/// Comprime imágenes PNG a WebP desde la terminal
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {}

fn main() {
    Args::try_parse().unwrap_or_else(|error| exit_with_error(&error));

    // Texto plano si no hay terminal o si esta no admite la interfaz.
    if !io::stdout().is_terminal() || ui::print(&ui::views::welcome(WELCOME)).is_err() {
        println!("{WELCOME}");
    }
}

/// Muestra el error de argumentos y termina con el código de salida de clap.
fn exit_with_error(error: &clap::Error) -> ! {
    // --help y --version también llegan como "error", pero van a stdout.
    // ratatui consulta el cursor por stdout, así que ambos deben ser terminales.
    let use_ui = error.use_stderr() && io::stdout().is_terminal() && io::stderr().is_terminal();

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
