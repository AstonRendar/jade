use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::read_appearance::snippet_path;
use crate::domain::port::NoteRepository;

pub struct ReadSnippetRequest {
    pub vault_root: String,
    pub name: String,
}

/// The CSS of `.obsidian/snippets/<name>.css`.
pub struct ReadSnippet<R> {
    repository: R,
}

impl<R: NoteRepository> ReadSnippet<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: NoteRepository> UseCase for ReadSnippet<R> {
    type Request = ReadSnippetRequest;
    type Response = String;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        Ok(self
            .repository
            .read_text(&root, &snippet_path(&request.name)?)?)
    }
}
