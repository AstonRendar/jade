use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::{NotePath, VaultPath};

pub struct CreateNoteRequest {
    pub vault_root: String,
    pub folder: Option<String>,
    pub title: String,
    /// The note open when it was asked for, for a new note placed next to it.
    pub from: Option<String>,
}

pub struct CreateNote<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> CreateNote<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for CreateNote<R, F> {
    type Request = CreateNoteRequest;
    type Response = NotePath;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let folder = match request.folder.as_deref() {
            Some(folder) => Some(VaultPath::parse(folder)?),
            None => obsidian_settings::new_note_folder(
                &self.repository,
                &self.format,
                &root,
                request.from.as_deref(),
            ),
        };
        let path = NotePath::from_title(folder.as_ref(), &request.title)?;
        if self.repository.entry_exists(&root, path.as_vault_path())? {
            return Err(NotesError::AlreadyExists(path.as_vault_path().clone()));
        }
        self.repository.write(&root, &path, "")?;
        Ok(path)
    }
}
