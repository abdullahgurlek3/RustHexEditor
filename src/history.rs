use crate::document::Document;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditOp {
    Overwrite { offset: usize, old: u8, new: u8 },
    Insert { offset: usize, byte: u8 },
    Delete { offset: usize, byte: u8 },
}

impl EditOp {
    fn offset(self) -> usize {
        match self { Self::Overwrite { offset, .. } | Self::Insert { offset, .. } | Self::Delete { offset, .. } => offset }
    }
}

impl Document {
    pub fn apply_op(&mut self, op: EditOp) {
        self.redo_stack.clear();
        self.exec_op(op);
        self.undo_stack.push(op);
    }
    fn exec_op(&mut self, op: EditOp) {
        match op {
            EditOp::Overwrite { offset, new, .. } => self.data[offset] = new,
            EditOp::Insert { offset, byte } => self.data.insert(offset, byte),
            EditOp::Delete { offset, .. } => { self.data.remove(offset); }
        }
        self.dirty = true;
    }
    pub fn undo(&mut self) -> Option<usize> {
        let op = self.undo_stack.pop()?;
        let rev = match op {
            EditOp::Overwrite { offset, old, new } => EditOp::Overwrite { offset, old: new, new: old },
            EditOp::Insert { offset, byte } => EditOp::Delete { offset, byte },
            EditOp::Delete { offset, byte } => EditOp::Insert { offset, byte },
        };
        self.exec_op(rev);
        self.redo_stack.push(op);
        Some(op.offset())
    }
    pub fn redo(&mut self) -> Option<usize> {
        let op = self.redo_stack.pop()?;
        self.exec_op(op);
        self.undo_stack.push(op);
        Some(op.offset())
    }
}
