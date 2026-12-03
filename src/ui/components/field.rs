use ratatui::{buffer::Buffer, layout::Rect, style::Style, text::Line, widgets::Widget};

use crate::ui::{Component, theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldState {
    Normal,
    Focused,
    Disabled,
}

/// Campo de un formulario: etiqueta y valor que cambia con ← →.
pub struct Field<'a> {
    label: &'a str,
    value: String,
    state: FieldState,
}

impl<'a> Field<'a> {
    pub fn new(label: &'a str, value: String, state: FieldState) -> Self {
        Self {
            label,
            value,
            state,
        }
    }
}

impl Component for Field<'_> {
    fn height(&self) -> u16 {
        1
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let Self { label, value, .. } = self;
        let (text, style) = match self.state {
            FieldState::Normal => (format!("  {label:<16}  {value}"), Style::new()),
            FieldState::Focused => (format!("> {label:<16}‹ {value} ›"), theme::HIGHLIGHT),
            FieldState::Disabled => (format!("  {label:<16}  —"), theme::MUTED),
        };
        Line::styled(text, style).render(area, buf);
    }
}
