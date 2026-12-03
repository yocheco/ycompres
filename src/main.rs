mod ui;

use std::io::{self, IsTerminal};

use clap::{
    Parser,
    error::{ContextKind, ContextValue, ErrorKind},
};

const EXAMPLE: &str = "ycompres --name Ana --count 2";

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    name: String,

    /// Number of times to greet
    #[arg(short, long, default_value_t = 1)]
    count: u8,
}

fn main() -> io::Result<()> {
    let args = Args::try_parse().unwrap_or_else(|error| exit_with_error(&error));

    // Sin terminal (pipe o redirección) se imprime texto plano.
    if !io::stdout().is_terminal() {
        for _ in 0..args.count {
            println!("Hello {}!", args.name);
        }
        return Ok(());
    }

    ui::print(&ui::views::greetings(&args.name, args.count))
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

fn error_message(error: &clap::Error) -> String {
    let arg = error.get(ContextKind::InvalidArg);
    let value = error.get(ContextKind::InvalidValue);

    match (error.kind(), arg, value) {
        (ErrorKind::MissingRequiredArgument, Some(ContextValue::Strings(args)), _) => {
            format!("Falta el argumento {}", args.join(", "))
        }
        (ErrorKind::InvalidValue, Some(arg), Some(ContextValue::String(value)))
            if value.is_empty() =>
        {
            format!("Falta el valor de {arg}")
        }
        // Para el resto se usa el primer párrafo del mensaje de clap.
        _ => {
            let text = error.to_string();
            let first = text.split("\n\n").next().unwrap_or_default();
            first.trim_start_matches("error: ").trim_end().to_owned()
        }
    }
}
