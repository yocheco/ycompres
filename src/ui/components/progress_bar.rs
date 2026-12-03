use ratatui::{buffer::Buffer, layout::Rect, text::Line};

use super::Entry;
use crate::ui::{Component, theme};

/// Barra de 0 a 100 con un texto a la derecha.
pub struct ProgressBar {
    percent: u16,
    label: String,
}

impl ProgressBar {
    pub fn new(percent: u16, label: String) -> Self {
        Self {
            percent: percent.min(100),
            label,
        }
    }
}

impl Component for ProgressBar {
    fn height(&self, _width: u16) -> u16 {
        1
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let label_width = Line::raw(&self.label).width();
        let width = usize::from(area.width).saturating_sub(label_width + 1);
        let filled = width * usize::from(self.percent) / 100;
        let bar = "█".repeat(filled) + &"░".repeat(width - filled);

        Entry::new(bar, &*self.label)
            .style(theme::HIGHLIGHT)
            .render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing::draw;

    #[test]
    fn se_llena_segun_el_porcentaje() {
        for (percent, expected) in [
            (0, "░░░░░░░░░░ x"),
            (50, "█████░░░░░ x"),
            (99, "█████████░ x"),
            (100, "██████████ x"),
            (900, "██████████ x"),
        ] {
            assert_eq!(
                draw(&ProgressBar::new(percent, "x".into()), 12, 1),
                [expected]
            );
        }
    }

    #[test]
    fn un_area_pequena_no_provoca_panic() {
        for width in 0..6 {
            draw(&ProgressBar::new(50, "50 %".into()), width, 1);
        }
    }
}
