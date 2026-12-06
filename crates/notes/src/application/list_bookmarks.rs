use jade_shared::application::use_case::UseCase;

use super::bookmarks_file;
use super::error::{vault_root, NotesError};
use crate::domain::model::Bookmark;
use crate::domain::port::{DataFormat, NoteRepository};

pub struct ListBookmarksRequest {
    pub vault_root: String,
}

pub struct ListBookmarks<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ListBookmarks<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ListBookmarks<R, F> {
    type Request = ListBookmarksRequest;
    type Response = Vec<Bookmark>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        Ok(bookmarks_file::load(&self.repository, &self.format, &root)?.items())
    }
}
