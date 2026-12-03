//! Pruebas de extremo a extremo en una pseudoterminal, como las usaría una persona.
//!
//! La salida pasa por un emulador de terminal (`vt100`): ratatui solo reescribe
//! las celdas que cambian, así que el texto no aparece seguido en la salida cruda.

use std::{
    fs,
    num::NonZeroU16,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

use image::RgbImage;
use rexpect::{
    process::WaitStatus,
    reader::Options,
    session::{PtySession, spawn_with_options},
};
use tempfile::{TempDir, tempdir};

const ROWS: NonZeroU16 = NonZeroU16::new(30).unwrap();
const COLS: NonZeroU16 = NonZeroU16::new(80).unwrap();
const TIMEOUT: Duration = Duration::from_secs(20);
const ENTER: &str = "\r";
const ESC: &str = "\x1b";
const DOWN: &str = "\x1b[B";
/// Pregunta por la posición del cursor que hace ratatui al imprimir el resumen.
const CURSOR_QUERY: &[u8] = b"\x1b[6n";

struct Terminal {
    session: PtySession,
    screen: vt100::Parser,
    output: Vec<u8>,
}

impl Terminal {
    fn start(dir: &Path) -> Self {
        // stty fija el tamaño; sin él, la pseudoterminal mide 0×0.
        let mut command = Command::new("sh");
        command
            .args([
                "-c",
                &format!("stty rows {ROWS} cols {COLS} && exec \"$0\""),
            ])
            .arg(env!("CARGO_BIN_EXE_ycompres"))
            .current_dir(dir);

        let options = Options::new().timeout_ms(Some(TIMEOUT.as_millis() as u64));
        Self {
            session: spawn_with_options(command, options).unwrap(),
            screen: vt100::Parser::new(ROWS, COLS, 0),
            output: Vec::new(),
        }
    }

    /// Procesa la salida disponible; devuelve `false` si no había nada.
    fn pump(&mut self) -> bool {
        let mut read = false;
        // rexpect entrega cada byte como un carácter.
        while let Some(c) = self.session.try_read() {
            read = true;
            let byte = c as u8;
            self.output.push(byte);
            self.screen.process(&[byte]);
            if self.output.ends_with(CURSOR_QUERY) {
                let (row, col) = self.screen.screen().cursor_position();
                self.send(&format!("\x1b[{};{}R", row + 1, col + 1));
            }
        }
        read
    }

    fn send(&mut self, keys: &str) {
        self.session.send(keys).unwrap();
        self.session.flush().unwrap();
    }

    fn contents(&self) -> String {
        self.screen.screen().contents()
    }

    fn wait_for(&mut self, text: &str) {
        let start = Instant::now();
        while !self.contents().contains(text) {
            assert!(
                start.elapsed() < TIMEOUT,
                "no apareció {text:?}; pantalla:\n{}",
                self.contents()
            );
            if !self.pump() {
                thread::sleep(Duration::from_millis(10));
            }
        }
    }

    /// Pulsa una tecla y espera a que aparezca `expected`.
    fn press(&mut self, key: &str, expected: &str) {
        self.send(key);
        self.wait_for(expected);
    }

    /// Espera a que termine; devuelve el código de salida.
    fn finish(&mut self) -> i32 {
        let start = Instant::now();
        loop {
            self.pump();
            match self.session.process().status() {
                Some(WaitStatus::Exited(_, code)) => {
                    // Lo que quedara por leer.
                    thread::sleep(Duration::from_millis(50));
                    self.pump();
                    return code;
                }
                Some(WaitStatus::StillAlive) | None => {}
                Some(status) => panic!("terminó de forma inesperada: {status:?}"),
            }
            assert!(
                start.elapsed() < TIMEOUT,
                "no terminó; pantalla:\n{}",
                self.contents()
            );
            thread::sleep(Duration::from_millis(10));
        }
    }
}

/// Carpeta con dos PNG válidos.
fn folder() -> TempDir {
    let dir = tempdir().unwrap();
    for name in ["a.png", "b.png"] {
        RgbImage::new(16, 16).save(dir.path().join(name)).unwrap();
    }
    dir
}

/// Carpeta con dos PNG y un `webp/a.webp` anterior.
fn folder_with_existing() -> TempDir {
    let dir = folder();
    fs::create_dir(dir.path().join("webp")).unwrap();
    fs::write(dir.path().join("webp/a.webp"), "anterior").unwrap();
    dir
}

/// Abre ycompres y avanza hasta el destino.
fn until_destination(dir: &Path) -> Terminal {
    let mut terminal = Terminal::start(dir);
    terminal.wait_for("2 de 2 seleccionados");
    terminal.press(ENTER, "configuración");
    terminal.press(ENTER, "Carpeta donde se guardan");
    terminal
}

fn is_webp(path: &Path) -> bool {
    fs::read(path).is_ok_and(|bytes| bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP")
}

#[test]
fn comprime_los_png_con_los_valores_iniciales() {
    let dir = folder();
    let mut terminal = until_destination(dir.path());
    terminal.send(ENTER);

    assert_eq!(terminal.finish(), 0);
    assert!(terminal.contents().contains("resumen · 2 de 2 comprimidos"));
    assert!(is_webp(&dir.path().join("webp/a.webp")));
    assert!(is_webp(&dir.path().join("webp/b.webp")));
}

#[test]
fn esc_sale_sin_escribir_nada_y_restaura_la_terminal() {
    let dir = folder();
    let mut terminal = Terminal::start(dir.path());
    terminal.wait_for("seleccionados");
    terminal.send(ESC);

    assert_eq!(terminal.finish(), 0);
    let screen = terminal.screen.screen();
    assert!(
        !screen.alternate_screen(),
        "sigue en la pantalla alternativa"
    );
    assert!(!screen.hide_cursor(), "el cursor sigue oculto");
    assert!(!dir.path().join("webp").exists());
}

#[test]
fn el_popup_conserva_por_defecto_los_webp_existentes() {
    let dir = folder_with_existing();
    let mut terminal = until_destination(dir.path());
    terminal.press(ENTER, "ya existe 1 archivo WebP");
    terminal.send(ENTER);

    assert_eq!(terminal.finish(), 0);
    assert!(terminal.contents().contains("resumen · 1 de 2 comprimidos"));
    assert_eq!(
        fs::read(dir.path().join("webp/a.webp")).unwrap(),
        b"anterior"
    );
    assert!(is_webp(&dir.path().join("webp/b.webp")));
}

#[test]
fn el_popup_reemplaza_si_se_elige() {
    let dir = folder_with_existing();
    let mut terminal = until_destination(dir.path());
    terminal.press(ENTER, "ya existe 1 archivo WebP");
    terminal.press(DOWN, "> Sí, borrar");
    terminal.send(ENTER);

    assert_eq!(terminal.finish(), 0);
    assert!(is_webp(&dir.path().join("webp/a.webp")));
}
