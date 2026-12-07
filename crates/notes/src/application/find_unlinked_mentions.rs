use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::NoteRepository;
use crate::domain::service::{Mention, MentionFinder};
use crate::domain::value_object::NotePath;

pub struct FindUnlinkedMentionsRequest {
    pub vault_root: String,
    pub path: String,
}

pub struct FindUnlinkedMentions<R> {
    repository: R,
}

impl<R: NoteRepository> FindUnlinkedMentions<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: NoteRepository> UseCase for FindUnlinkedMentions<R> {
    type Request = FindUnlinkedMentionsRequest;
    type Response = Vec<Mention>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let path = NotePath::parse(&request.path)?;
        let notes = self.repository.notes(&root)?;
        Ok(MentionFinder.find(&path, &notes))
    }
}
