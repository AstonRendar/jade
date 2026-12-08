use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APP_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::FilesAndLinks;

pub struct ReadFilesAndLinksRequest {
    pub vault_root: String,
}

pub struct ReadFilesAndLinks<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ReadFilesAndLinks<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ReadFilesAndLinks<R, F> {
    type Request = ReadFilesAndLinksRequest;
    type Response = FilesAndLinks;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let settings = obsidian_settings::read(&self.repository, &self.format, &root, APP_SETTINGS);
        Ok(FilesAndLinks::from_settings(&settings))
    }
}
