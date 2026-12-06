use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::{Base, InvalidBaseError};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{FrontmatterWriter, NoteDefaultsReader};
use crate::domain::value_object::{NotePath, VaultPath};

const BASE_EXTENSION: &str = ".base";

/// Creates a note that the view shows: in the folder its filters require (the base's
/// folder otherwise) and with the properties and tags they require.
pub struct AddNoteToBaseRequest {
    pub vault_root: String,
    pub base: String,
    pub view: Option<String>,
    pub title: String,
}

pub struct AddNoteToBase<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> AddNoteToBase<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for AddNoteToBase<R, F> {
    type Request = AddNoteToBaseRequest;
    type Response = NotePath;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let path = VaultPath::parse(&request.base)?;
        if !path.file_name().to_lowercase().ends_with(BASE_EXTENSION) {
            return Err(NotesError::InvalidPath(request.base));
        }
        let text = self.repository.read_text(&root, &path)?;
        let data = self
            .format
            .parse(&text)
            .map_err(|error| NotesError::InvalidBase(error.0))?;
        let base = Base::from_data(&data)
            .map_err(|error: InvalidBaseError| NotesError::InvalidBase(error.to_string()))?;
        let view = request
            .view
            .and_then(|name| base.views.iter().find(|view| view.name == name))
            .unwrap_or(&base.views[0]);
        let defaults = NoteDefaultsReader.read(&base, view);
        let folder = match defaults.folder.filter(|folder| !folder.is_empty()) {
            Some(folder) => Some(VaultPath::parse(&folder)?),
            None => path.parent(),
        };
        let note = NotePath::from_title(folder.as_ref(), &request.title)?;
        if self.repository.entry_exists(&root, note.as_vault_path())? {
            return Err(NotesError::AlreadyExists(note.as_vault_path().clone()));
        }
        let content = FrontmatterWriter.write("", &defaults.properties);
        self.repository.write(&root, &note, &content)?;
        Ok(note)
    }
}
