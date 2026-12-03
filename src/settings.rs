//! Configuración de la compresión y estado de su pantalla.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::app::Action;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Lossy,
    Lossless,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub mode: Mode,
    /// 0–100; solo con pérdida.
    pub quality: u8,
    /// 0–100; solo con pérdida.
    pub alpha_quality: u8,
    /// 0–6; más alto es más lento y, en general, pesa menos.
    pub effort: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Lossy,
            quality: 80,
            alpha_quality: 100,
            effort: 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Mode,
    Quality,
    AlphaQuality,
    Effort,
}

impl Field {
    pub const ALL: [Self; 4] = [Self::Mode, Self::Quality, Self::AlphaQuality, Self::Effort];
}

#[derive(Debug, Default)]
pub struct SettingsForm {
    settings: Settings,
    /// Posición en [`Field::ALL`]; nunca apunta a un campo deshabilitado.
    cursor: usize,
}

impl SettingsForm {
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn field(&self) -> Field {
        Field::ALL[self.cursor]
    }

    /// Calidad y alpha no se aplican sin pérdida.
    pub fn is_enabled(&self, field: Field) -> bool {
        match field {
            Field::Mode | Field::Effort => true,
            Field::Quality | Field::AlphaQuality => self.settings.mode == Mode::Lossy,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Enter => return Action::Next,
            KeyCode::Esc => return Action::Back,
            KeyCode::Up => self.move_to((0..self.cursor).rev()),
            KeyCode::Down => self.move_to(self.cursor + 1..Field::ALL.len()),
            KeyCode::Left => self.change(false),
            KeyCode::Right => self.change(true),
            _ => {}
        }
        Action::Stay
    }

    /// Va al primer campo habilitado de `positions`, si lo hay.
    fn move_to(&mut self, mut positions: impl Iterator<Item = usize>) {
        if let Some(position) = positions.find(|index| self.is_enabled(Field::ALL[*index])) {
            self.cursor = position;
        }
    }

    fn change(&mut self, up: bool) {
        let field = self.field();
        let settings = &mut self.settings;
        match field {
            Field::Mode => {
                settings.mode = match settings.mode {
                    Mode::Lossy => Mode::Lossless,
                    Mode::Lossless => Mode::Lossy,
                }
            }
            Field::Quality => step(&mut settings.quality, up, 5, 100),
            Field::AlphaQuality => step(&mut settings.alpha_quality, up, 5, 100),
            Field::Effort => step(&mut settings.effort, up, 1, 6),
        }
    }
}

fn step(value: &mut u8, up: bool, amount: u8, max: u8) {
    *value = if up {
        value.saturating_add(amount).min(max)
    } else {
        value.saturating_sub(amount)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(form: &mut SettingsForm, code: KeyCode, times: usize) {
        for _ in 0..times {
            form.handle_key(code.into());
        }
    }

    #[test]
    fn valores_iniciales() {
        let expected = Settings {
            mode: Mode::Lossy,
            quality: 80,
            alpha_quality: 100,
            effort: 4,
        };
        assert_eq!(SettingsForm::default().settings(), &expected);
    }

    #[test]
    fn el_cursor_recorre_los_campos_sin_salirse() {
        let mut form = SettingsForm::default();
        press(&mut form, KeyCode::Up, 1);
        assert_eq!(form.field(), Field::Mode);

        press(&mut form, KeyCode::Down, 1);
        assert_eq!(form.field(), Field::Quality);

        press(&mut form, KeyCode::Down, 9);
        assert_eq!(form.field(), Field::Effort);
    }

    #[test]
    fn calidad_y_alpha_cambian_de_5_en_5_entre_0_y_100() {
        let mut form = SettingsForm::default();
        press(&mut form, KeyCode::Down, 1);
        press(&mut form, KeyCode::Right, 1);
        assert_eq!(form.settings().quality, 85);
        press(&mut form, KeyCode::Right, 30);
        assert_eq!(form.settings().quality, 100);
        press(&mut form, KeyCode::Left, 30);
        assert_eq!(form.settings().quality, 0);

        press(&mut form, KeyCode::Down, 1);
        press(&mut form, KeyCode::Left, 1);
        assert_eq!(form.settings().alpha_quality, 95);
    }

    #[test]
    fn el_esfuerzo_cambia_de_1_en_1_entre_0_y_6() {
        let mut form = SettingsForm::default();
        press(&mut form, KeyCode::Down, 3);
        press(&mut form, KeyCode::Right, 1);
        assert_eq!(form.settings().effort, 5);
        press(&mut form, KeyCode::Right, 9);
        assert_eq!(form.settings().effort, 6);
        press(&mut form, KeyCode::Left, 9);
        assert_eq!(form.settings().effort, 0);
    }

    #[test]
    fn sin_perdida_deshabilita_y_salta_calidad_y_alpha() {
        let mut form = SettingsForm::default();
        press(&mut form, KeyCode::Right, 1);
        assert_eq!(form.settings().mode, Mode::Lossless);
        assert!(!form.is_enabled(Field::Quality));
        assert!(!form.is_enabled(Field::AlphaQuality));

        press(&mut form, KeyCode::Down, 1);
        assert_eq!(form.field(), Field::Effort);
        press(&mut form, KeyCode::Up, 1);
        assert_eq!(form.field(), Field::Mode);

        press(&mut form, KeyCode::Left, 1);
        assert_eq!(form.settings(), &Settings::default());
        assert!(Field::ALL.iter().all(|field| form.is_enabled(*field)));
    }

    #[test]
    fn enter_avanza_y_esc_vuelve() {
        let mut form = SettingsForm::default();
        assert_eq!(form.handle_key(KeyCode::Enter.into()), Action::Next);
        assert_eq!(form.handle_key(KeyCode::Esc.into()), Action::Back);
    }
}
