pub mod components;
mod theme;
pub mod views;

use std::io::{self, Write};

use ratatui::{
    Terminal, TerminalOptions, Viewport, backend::CrosstermBackend, buffer::Buffer, layout::Rect,
};

/// Pieza reutilizable de la interfaz: sabe cuánto ocupa y cómo dibujarse.
pub trait Component {
    /// Alto en filas que necesita el componente con ese ancho.
    fn height(&self, width: u16) -> u16;

    fn render(&self, area: Rect, buf: &mut Buffer);
}

/// Imprime un componente en stdout, sin ocupar la pantalla completa.
pub fn print(component: &impl Component) -> io::Result<()> {
    print_to(io::stdout(), component)
}

/// Igual que [`print`], pero en stderr.
pub fn eprint(component: &impl Component) -> io::Result<()> {
    print_to(io::stderr(), component)
}

fn print_to(writer: impl Write, component: &impl Component) -> io::Result<()> {
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(writer),
        TerminalOptions {
            viewport: Viewport::Inline(1),
        },
    )?;

    // insert_before conserva la salida en el historial aunque supere el alto de la terminal.
    let width = terminal.size()?.width;
    terminal.insert_before(component.height(width), |buf| {
        component.render(buf.area, buf)
    })?;

    // Deja el cursor debajo de lo impreso para que el prompt no lo pise.
    let below = terminal.get_frame().area().as_position();
    terminal.set_cursor_position(below)
}

#[cfg(test)]
pub mod testing {
    use super::*;

    /// Dibuja el componente en memoria y devuelve el texto de cada fila.
    pub fn draw(component: &impl Component, width: u16, height: u16) -> Vec<String> {
        let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
        component.render(buf.area, &mut buf);

        (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
            .collect()
    }
}
