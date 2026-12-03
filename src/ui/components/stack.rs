use ratatui::{buffer::Buffer, layout::Rect};

use crate::ui::Component;

/// Apila componentes en vertical; los hijos pueden ser de tipos distintos.
#[derive(Default)]
pub struct Stack<'a> {
    children: Vec<Box<dyn Component + 'a>>,
}

impl<'a> Stack<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, component: impl Component + 'a) -> Self {
        self.children.push(Box::new(component));
        self
    }
}

impl Component for Stack<'_> {
    fn height(&self, width: u16) -> u16 {
        self.children
            .iter()
            .fold(0, |total, child| total.saturating_add(child.height(width)))
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let mut rest = area;
        for child in &self.children {
            let height = child.height(rest.width).min(rest.height);
            child.render(Rect { height, ..rest }, buf);
            rest.y += height;
            rest.height -= height;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing::draw;

    use crate::ui::components::Text;

    #[test]
    fn apila_hijos_de_distinto_alto() {
        let stack = Stack::new()
            .child(Text::new("uno dos"))
            .child(Text::new("tres"));

        assert_eq!(stack.height(4), 3);
        assert_eq!(draw(&stack, 4, 3), ["uno ", "dos ", "tres"]);
    }

    #[test]
    fn recorta_lo_que_no_cabe() {
        let stack = Stack::new().child(Text::new("a")).child(Text::new("b"));
        assert_eq!(draw(&stack, 1, 1), ["a"]);
    }

    #[test]
    fn vacio_no_ocupa_espacio() {
        assert_eq!(Stack::new().height(10), 0);
    }
}
