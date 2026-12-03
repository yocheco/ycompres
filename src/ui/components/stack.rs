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
    fn height(&self) -> u16 {
        self.children
            .iter()
            .fold(0, |total, child| total.saturating_add(child.height()))
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let mut rest = area;
        for child in &self.children {
            let height = child.height().min(rest.height);
            child.render(Rect { height, ..rest }, buf);
            rest.y += height;
            rest.height -= height;
        }
    }
}
