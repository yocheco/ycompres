//! Estado de la app y paso entre pantallas: recibe teclas, no dibuja.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    destination::DestinationForm, job::Job, scan::PngFile, selection::Selection,
    settings::SettingsForm,
};

/// Lo que pide una pantalla tras recibir una tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Stay,
    Next,
    Back,
}

/// Lo que debe hacer el programa tras recibir una tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    /// Se completaron todas las pantallas.
    Finish,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Selection,
    Settings,
    Destination,
}

#[derive(Debug)]
pub struct App {
    pub screen: Screen,
    pub selection: Selection,
    pub settings: SettingsForm,
    pub destination: DestinationForm,
}

impl App {
    pub fn new(files: Vec<PngFile>) -> Self {
        Self {
            screen: Screen::Selection,
            selection: Selection::new(files),
            settings: SettingsForm::default(),
            destination: DestinationForm::default(),
        }
    }

    /// Lote con lo elegido en las pantallas.
    pub fn job(&self) -> Job {
        Job {
            files: self.selection.selected().cloned().collect(),
            settings: self.settings.settings().clone(),
            dir: self.destination.dir(),
            replace: self.destination.replace(),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome {
        if is_ctrl_c(key) {
            return Outcome::Quit;
        }

        let action = match self.screen {
            Screen::Selection => self.selection.handle_key(key),
            Screen::Settings => self.settings.handle_key(key),
            Screen::Destination => {
                let files: Vec<_> = self.selection.selected().collect();
                self.destination.handle_key(key, &files)
            }
        };
        match (self.screen, action) {
            (_, Action::Stay) => {}
            (Screen::Selection, Action::Next) => self.screen = Screen::Settings,
            (Screen::Selection, Action::Back) => return Outcome::Quit,
            (Screen::Settings, Action::Next) => self.screen = Screen::Destination,
            (Screen::Settings, Action::Back) => self.screen = Screen::Selection,
            (Screen::Destination, Action::Next) => return Outcome::Finish,
            (Screen::Destination, Action::Back) => self.screen = Screen::Settings,
        }
        Outcome::Continue
    }
}

pub fn is_ctrl_c(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::new(vec![PngFile {
            path: "a.png".into(),
            name: "a.png".into(),
            size: 1,
        }])
    }

    fn press(app: &mut App, code: KeyCode) -> Outcome {
        app.handle_key(code.into())
    }

    #[test]
    fn enter_avanza_hasta_terminar() {
        let mut app = app();
        assert_eq!(app.screen, Screen::Selection);

        assert_eq!(press(&mut app, KeyCode::Enter), Outcome::Continue);
        assert_eq!(app.screen, Screen::Settings);

        assert_eq!(press(&mut app, KeyCode::Enter), Outcome::Continue);
        assert_eq!(app.screen, Screen::Destination);

        // Una carpeta que no existe no tiene conflictos.
        let dir = tempfile::tempdir().unwrap();
        app.destination = DestinationForm::new(dir.path().join("x").to_str().unwrap());
        assert_eq!(press(&mut app, KeyCode::Enter), Outcome::Finish);
    }

    #[test]
    fn no_avanza_sin_archivos_marcados() {
        let mut app = app();
        press(&mut app, KeyCode::Char('a'));

        assert_eq!(press(&mut app, KeyCode::Enter), Outcome::Continue);
        assert_eq!(app.screen, Screen::Selection);
    }

    #[test]
    fn esc_vuelve_sin_perder_los_valores_y_sale_en_la_primera() {
        let mut app = app();
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Left);
        assert_eq!(app.settings.settings().quality, 75);

        assert_eq!(press(&mut app, KeyCode::Esc), Outcome::Continue);
        assert_eq!(app.screen, Screen::Selection);

        press(&mut app, KeyCode::Enter);
        assert_eq!(app.settings.settings().quality, 75);

        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char('2'));
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.screen, Screen::Settings);
        assert_eq!(app.destination.input(), "webp2");

        press(&mut app, KeyCode::Esc);
        assert_eq!(press(&mut app, KeyCode::Esc), Outcome::Quit);
    }

    #[test]
    fn ctrl_c_sale_desde_cualquier_pantalla_pero_c_no() {
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        let mut app = app();
        assert_eq!(press(&mut app, KeyCode::Char('c')), Outcome::Continue);
        assert_eq!(app.handle_key(ctrl_c), Outcome::Quit);

        press(&mut app, KeyCode::Enter);
        assert_eq!(app.handle_key(ctrl_c), Outcome::Quit);
    }
}
