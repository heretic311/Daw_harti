use crate::document::ProjectDocument;

#[derive(Debug, Default)]
pub struct UndoHistory {
    undo_stack: Vec<ProjectDocument>,
    redo_stack: Vec<ProjectDocument>,
    max_depth: usize,
}

impl UndoHistory {
    pub fn new(max_depth: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_depth: max_depth.max(1),
        }
    }

    pub fn push(&mut self, snapshot: ProjectDocument) {
        if self.undo_stack.len() == self.max_depth {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(snapshot);
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: ProjectDocument) -> Option<ProjectDocument> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(current);
        Some(prev)
    }

    pub fn redo(&mut self, current: ProjectDocument) -> Option<ProjectDocument> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(current);
        Some(next)
    }
}
