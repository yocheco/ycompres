//! Estado de la pantalla de selección: recibe teclas, no dibuja.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::scan::PngFile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Seguir en la pantalla.
    Stay,
    /// Avanzar con los archivos marcados.
    Confirm,
    /// Salir del programa.
    Quit,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub file: PngFile,
    pub checked: bool,
}

#[derive(Debug)]
pub struct Selection {
    items: Vec<Item>,
    cursor: usize,
    empty_warning: bool,
}

impl Selection {
    /// Empieza con todos los archivos marcados.
    pub fn new(files: Vec<PngFile>) -> Self {
        let items = files
            .into_iter()
            .map(|file| Item {
                file,
                checked: true,
            })
            .collect();
        Self {
            items,
            cursor: 0,
            empty_warning: false,
        }
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Indica si se intentó avanzar sin archivos marcados.
    pub fn empty_warning(&self) -> bool {
        self.empty_warning
    }

    pub fn selected(&self) -> impl Iterator<Item = &PngFile> {
        self.items
            .iter()
            .filter(|item| item.checked)
            .map(|item| &item.file)
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Action {
        self.empty_warning = false;

        match key.code {
            KeyCode::Esc => return Action::Quit,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Action::Quit;
            }
            KeyCode::Enter if self.selected().next().is_some() => return Action::Confirm,
            KeyCode::Enter => self.empty_warning = true,
            KeyCode::Up => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Down if self.cursor + 1 < self.items.len() => self.cursor += 1,
            KeyCode::Char(' ') => {
                if let Some(item) = self.items.get_mut(self.cursor) {
                    item.checked = !item.checked;
                }
            }
            KeyCode::Char('a') => {
                let check = !self.items.iter().all(|item| item.checked);
                for item in &mut self.items {
                    item.checked = check;
                }
            }
            _ => {}
        }
        Action::Stay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selection(names: &[&str]) -> Selection {
        let files = names.iter().map(|name| PngFile {
            path: name.into(),
            name: name.to_string(),
            size: 1,
        });
        Selection::new(files.collect())
    }

    fn press(selection: &mut Selection, code: KeyCode) -> Action {
        selection.handle_key(code.into())
    }

    fn selected(selection: &Selection) -> Vec<&str> {
        selection
            .selected()
            .map(|file| file.name.as_str())
            .collect()
    }

    #[test]
    fn empieza_con_todo_marcado() {
        assert_eq!(selected(&selection(&["a", "b"])), ["a", "b"]);
    }

    #[test]
    fn espacio_cambia_solo_el_archivo_del_cursor() {
        let mut s = selection(&["a", "b", "c"]);
        press(&mut s, KeyCode::Down);
        press(&mut s, KeyCode::Char(' '));
        assert_eq!(selected(&s), ["a", "c"]);

        press(&mut s, KeyCode::Char(' '));
        assert_eq!(selected(&s), ["a", "b", "c"]);
    }

    #[test]
    fn el_cursor_no_sale_de_la_lista() {
        let mut s = selection(&["a", "b"]);
        press(&mut s, KeyCode::Up);
        assert_eq!(s.cursor(), 0);

        for _ in 0..5 {
            press(&mut s, KeyCode::Down);
        }
        assert_eq!(s.cursor(), 1);
    }

    #[test]
    fn a_marca_todos_o_los_desmarca_si_ya_lo_estan() {
        let mut s = selection(&["a", "b"]);
        press(&mut s, KeyCode::Char(' '));
        press(&mut s, KeyCode::Char('a'));
        assert_eq!(selected(&s), ["a", "b"]);

        press(&mut s, KeyCode::Char('a'));
        assert!(selected(&s).is_empty());
    }

    #[test]
    fn enter_confirma_si_hay_archivos_marcados() {
        assert_eq!(
            press(&mut selection(&["a"]), KeyCode::Enter),
            Action::Confirm
        );
    }

    #[test]
    fn enter_sin_archivos_marcados_avisa_hasta_la_siguiente_tecla() {
        let mut s = selection(&["a"]);
        press(&mut s, KeyCode::Char('a'));
        assert_eq!(press(&mut s, KeyCode::Enter), Action::Stay);
        assert!(s.empty_warning());

        press(&mut s, KeyCode::Char(' '));
        assert!(!s.empty_warning());
    }

    #[test]
    fn esc_y_ctrl_c_salen_pero_c_no() {
        let mut s = selection(&["a"]);
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);

        assert_eq!(press(&mut s, KeyCode::Esc), Action::Quit);
        assert_eq!(s.handle_key(ctrl_c), Action::Quit);
        assert_eq!(press(&mut s, KeyCode::Char('c')), Action::Stay);
    }
}
