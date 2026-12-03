//! Estilos compartidos por los componentes.

use ratatui::style::{Color, Modifier, Style};

pub const BORDER: Style = Style::new().fg(Color::Cyan);
pub const ERROR: Style = Style::new().fg(Color::Red);
pub const WARNING: Style = Style::new().fg(Color::Yellow);
pub const MUTED: Style = Style::new().fg(Color::DarkGray);
pub const HIGHLIGHT: Style = Style::new().fg(Color::Green).add_modifier(Modifier::BOLD);
