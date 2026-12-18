use jade_shared::application::use_case::UseCase;

use super::canvas_file::{self, CANVAS_EXTENSION};
use super::error::{vault_root, NotesError};
use crate::domain::model::Canvas;
use crate::domain::port::NoteRepository;
use crate::domain::value_object::{Data, VaultPath};

pub struct CreateCanvasRequest {
    pub vault_root: String,
    pub folder: Option<String>,
    pub name: String,
}

/// An empty `.canvas` file.
pub struct CreateCanvas<R> {
    repository: R,
}

impl<R: NoteRepository> CreateCanvas<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: NoteRepository> UseCase for CreateCanvas<R> {
    type Request = CreateCanvasRequest;
    type Response = VaultPath;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let name = request.name.trim();
        let name = name.strip_suffix(CANVAS_EXTENSION).unwrap_or(name);
        if name.is_empty() || name.contains('/') {
            return Err(NotesError::InvalidPath(request.name));
        }
        let file = format!("{name}{CANVAS_EXTENSION}");
        let path = match request.folder.as_deref() {
            Some(folder) => VaultPath::parse(folder)?.join(&file)?,
            None => VaultPath::parse(&file)?,
        };
        if self.repository.entry_exists(&root, &path)? {
            return Err(NotesError::AlreadyExists(path));
        }
        canvas_file::save(
            &self.repository,
            &root,
            &path,
            &Canvas::from_data(Data::Null)?,
        )?;
        Ok(path)
    }
}
