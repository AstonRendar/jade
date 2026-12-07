use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::NoteRepository;
use crate::domain::service::{GraphBuilder, LinkGraph};

pub struct BuildGraphRequest {
    pub vault_root: String,
}

pub struct BuildGraph<R> {
    repository: R,
}

impl<R: NoteRepository> BuildGraph<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: NoteRepository> UseCase for BuildGraph<R> {
    type Request = BuildGraphRequest;
    type Response = LinkGraph;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let notes = self.repository.notes(&root)?;
        Ok(GraphBuilder.build(&notes))
    }
}
