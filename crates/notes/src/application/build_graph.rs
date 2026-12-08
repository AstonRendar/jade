use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{GraphBuilder, LinkGraph};

pub struct BuildGraphRequest {
    pub vault_root: String,
}

pub struct BuildGraph<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> BuildGraph<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for BuildGraph<R, F> {
    type Request = BuildGraphRequest;
    type Response = LinkGraph;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let excluded = obsidian_settings::excluded_files(&self.repository, &self.format, &root);
        let mut notes = self.repository.notes(&root)?;
        notes.retain(|note| !excluded.excludes(note.path().as_str()));
        Ok(GraphBuilder.build(&notes))
    }
}
