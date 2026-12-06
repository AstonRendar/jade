use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::{BaseDocument, InvalidBaseError, ViewEdit};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::YamlWriter;
use crate::domain::value_object::VaultPath;

const BASE_EXTENSION: &str = ".base";

pub struct EditBaseViewRequest {
    pub vault_root: String,
    pub path: String,
    pub view: usize,
    pub edit: ViewEdit,
}

pub struct EditBaseView<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> EditBaseView<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for EditBaseView<R, F> {
    type Request = EditBaseViewRequest;
    /// The index of the view to show after the edit.
    type Response = usize;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let path = VaultPath::parse(&request.path)?;
        if !path.file_name().to_lowercase().ends_with(BASE_EXTENSION) {
            return Err(NotesError::InvalidPath(request.path));
        }
        let text = self.repository.read_text(&root, &path)?;
        let data = self
            .format
            .parse(&text)
            .map_err(|error| NotesError::InvalidBase(error.0))?;
        let invalid = |error: InvalidBaseError| NotesError::InvalidBase(error.to_string());
        let mut document = BaseDocument::from_data(data).map_err(invalid)?;
        let shown = document.edit(request.view, request.edit).map_err(invalid)?;
        let yaml = YamlWriter.write(&document.to_data());
        self.repository.write_bytes(&root, &path, yaml.as_bytes())?;
        Ok(shown)
    }
}
