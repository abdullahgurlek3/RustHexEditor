use crate::history::EditOp;
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Default)]
pub struct Document {
    pub data: Vec<u8>,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub undo_stack: Vec<EditOp>,
    pub redo_stack: Vec<EditOp>,
}

impl Document {
    pub fn from_bytes(data: Vec<u8>, path: Option<PathBuf>) -> Self {
        Self { data, path, dirty: false, ..Default::default() }
    }

    pub fn open(path: PathBuf) -> io::Result<Self> {
        let data = fs::read(&path)?;
        Ok(Self::from_bytes(data, Some(path)))
    }

    pub fn save(&mut self) -> io::Result<()> {
        let path = self.path.clone().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "No file path set")
        })?;
        fs::write(&path, &self.data)?;
        self.dirty = false;
        Ok(())
    }

    pub fn save_as(&mut self, path: PathBuf) -> io::Result<()> {
        fs::write(&path, &self.data)?;
        self.path = Some(path);
        self.dirty = false;
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}
