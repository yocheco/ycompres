//! Estado de la pantalla de destino y de su aviso de reemplazo.

use std::{env, path::PathBuf};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{app::Action, output, scan::PngFile};

/// Aviso de que algunos WebP ya existen.
#[derive(Debug)]
pub struct Conflict {
    pub existing: Vec<String>,
    /// Opción marcada; empieza en no reemplazar.
    pub replace: bool,
}

#[derive(Debug)]
pub struct DestinationForm {
    input: String,
    /// Posición en caracteres, no en bytes.
    cursor: usize,
    error: Option<String>,
    conflict: Option<Conflict>,
    replace: bool,
}

impl Default for DestinationForm {
    fn default() -> Self {
        Self::new("webp")
    }
}

impl DestinationForm {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.into(),
            cursor: input.chars().count(),
            error: None,
            conflict: None,
            replace: false,
        }
    }

    pub fn input(&self) -> &str {
        &self.input
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn conflict(&self) -> Option<&Conflict> {
        self.conflict.as_ref()
    }

    /// Indica si se eligió reemplazar los WebP que ya existen.
    pub fn replace(&self) -> bool {
        self.replace
    }

    pub fn dir(&self) -> PathBuf {
        let home = env::var_os("HOME").map(PathBuf::from);
        output::expand_home(self.input.trim(), home.as_deref())
    }

    pub fn handle_key(&mut self, key: KeyEvent, files: &[&PngFile]) -> Action {
        if let Some(conflict) = &mut self.conflict {
            match key.code {
                KeyCode::Up => conflict.replace = false,
                KeyCode::Down => conflict.replace = true,
                KeyCode::Esc => self.conflict = None,
                KeyCode::Enter => {
                    self.replace = conflict.replace;
                    self.conflict = None;
                    return Action::Next;
                }
                _ => {}
            }
            return Action::Stay;
        }

        match key.code {
            KeyCode::Enter => return self.submit(files),
            KeyCode::Esc => return Action::Back,
            _ => self.edit(key),
        }
        Action::Stay
    }

    fn submit(&mut self, files: &[&PngFile]) -> Action {
        self.replace = false;
        if self.input.trim().is_empty() {
            self.error = Some("Escribe una carpeta de destino".into());
            return Action::Stay;
        }

        match output::check(&self.dir(), files) {
            Ok(existing) if existing.is_empty() => return Action::Next,
            Ok(existing) => {
                self.conflict = Some(Conflict {
                    existing,
                    replace: false,
                });
            }
            Err(error) => self.error = Some(error),
        }
        Action::Stay
    }

    fn edit(&mut self, key: KeyEvent) {
        self.error = None;
        let len = self.input.chars().count();

        match key.code {
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(len),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = len,
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.input.remove(self.byte_index());
            }
            KeyCode::Delete if self.cursor < len => {
                self.input.remove(self.byte_index());
            }
            KeyCode::Char(c) if (key.modifiers - KeyModifiers::SHIFT).is_empty() => {
                self.input.insert(self.byte_index(), c);
                self.cursor += 1;
            }
            _ => {}
        }
    }

    /// Posición del cursor en bytes.
    fn byte_index(&self) -> usize {
        self.input
            .char_indices()
            .nth(self.cursor)
            .map_or(self.input.len(), |(index, _)| index)
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use tempfile::{TempDir, tempdir};

    use super::*;

    fn press(form: &mut DestinationForm, code: KeyCode) -> Action {
        let file = PngFile {
            path: "a.png".into(),
            name: "a.png".into(),
            size: 1,
        };
        form.handle_key(code.into(), &[&file])
    }

    /// Formulario cuyo destino ya contiene `a.webp`.
    fn with_conflict() -> (TempDir, DestinationForm) {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("a.webp"), "").unwrap();
        let mut form = DestinationForm::new(dir.path().to_str().unwrap());
        assert_eq!(press(&mut form, KeyCode::Enter), Action::Stay);
        (dir, form)
    }

    #[test]
    fn empieza_en_webp() {
        assert_eq!(DestinationForm::default().dir(), Path::new("webp"));
    }

    #[test]
    fn se_edita_en_cualquier_posicion_tambien_con_tildes() {
        let mut form = DestinationForm::new("añb");
        press(&mut form, KeyCode::Left);
        press(&mut form, KeyCode::Backspace);
        press(&mut form, KeyCode::Char('é'));
        assert_eq!(form.input(), "aéb");

        press(&mut form, KeyCode::Delete);
        press(&mut form, KeyCode::Delete);
        assert_eq!(form.input(), "aé");

        press(&mut form, KeyCode::Home);
        press(&mut form, KeyCode::Backspace);
        press(&mut form, KeyCode::Left);
        press(&mut form, KeyCode::Char('/'));
        press(&mut form, KeyCode::End);
        press(&mut form, KeyCode::Right);
        press(&mut form, KeyCode::Char('z'));
        assert_eq!(form.input(), "/aéz");
    }

    #[test]
    fn ctrl_mas_una_letra_no_escribe() {
        let mut form = DestinationForm::default();
        form.handle_key(
            KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
            &[],
        );
        assert_eq!(form.input(), "webp");
    }

    #[test]
    fn un_destino_vacio_muestra_un_error_hasta_editar() {
        let mut form = DestinationForm::new(" ");
        assert_eq!(press(&mut form, KeyCode::Enter), Action::Stay);
        assert_eq!(form.error(), Some("Escribe una carpeta de destino"));

        press(&mut form, KeyCode::Char('x'));
        assert_eq!(form.error(), None);
    }

    #[test]
    fn sin_conflictos_enter_avanza_y_esc_vuelve() {
        let dir = tempdir().unwrap();
        let mut form = DestinationForm::new(dir.path().to_str().unwrap());

        assert_eq!(press(&mut form, KeyCode::Enter), Action::Next);
        assert_eq!(press(&mut form, KeyCode::Esc), Action::Back);
    }

    #[test]
    fn si_ya_existen_abre_el_aviso_con_no_reemplazar_marcado() {
        let (_dir, mut form) = with_conflict();
        let conflict = form.conflict().unwrap();
        assert_eq!(conflict.existing, ["a.webp"]);
        assert!(!conflict.replace);

        assert_eq!(press(&mut form, KeyCode::Enter), Action::Next);
        assert!(!form.replace());
        assert!(form.conflict().is_none());
    }

    #[test]
    fn se_puede_elegir_reemplazar_sin_borrar_nada_todavia() {
        let (dir, mut form) = with_conflict();
        press(&mut form, KeyCode::Down);
        assert_eq!(press(&mut form, KeyCode::Enter), Action::Next);

        assert!(form.replace());
        assert!(dir.path().join("a.webp").exists());
    }

    #[test]
    fn esc_cierra_el_aviso_y_las_letras_no_editan_el_destino() {
        let (_dir, mut form) = with_conflict();
        let before = form.input().to_owned();
        press(&mut form, KeyCode::Char('x'));
        assert_eq!(press(&mut form, KeyCode::Esc), Action::Stay);

        assert!(form.conflict().is_none());
        assert_eq!(form.input(), before);
    }

    #[test]
    fn reemplazar_no_se_recuerda_al_volver_a_comprobar() {
        let (_dir, mut form) = with_conflict();
        press(&mut form, KeyCode::Down);
        press(&mut form, KeyCode::Enter);
        press(&mut form, KeyCode::Enter);

        assert!(!form.conflict().unwrap().replace);
        assert!(!form.replace());
    }
}
