use jade_shared::application::use_case::UseCase;

use super::canvas_file::{self, canvas_path};
use super::error::{vault_root, NotesError};
use crate::domain::model::{CanvasEdge, CanvasNode};
use crate::domain::port::{DataFormat, NoteRepository};

pub struct ReadCanvasRequest {
    pub vault_root: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanvasContent {
    pub nodes: Vec<CanvasNode>,
    pub edges: Vec<CanvasEdge>,
}

pub struct ReadCanvas<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ReadCanvas<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ReadCanvas<R, F> {
    type Request = ReadCanvasRequest;
    type Response = CanvasContent;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let path = canvas_path(&request.path)?;
        let canvas = canvas_file::load(&self.repository, &self.format, &root, &path, None)?;
        Ok(CanvasContent {
            nodes: canvas.nodes(),
            edges: canvas.edges(),
        })
    }
}
