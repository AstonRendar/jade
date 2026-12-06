use jade_shared::application::use_case::UseCase;

use super::bookmarks_file;
use super::error::{vault_root, NotesError};
use crate::domain::port::{DataFormat, NoteRepository};

pub struct RemoveBookmarkRequest {
    pub vault_root: String,
    pub position: Vec<usize>,
}

pub struct RemoveBookmark<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> RemoveBookmark<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for RemoveBookmark<R, F> {
    type Request = RemoveBookmarkRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let mut bookmarks = bookmarks_file::load(&self.repository, &self.format, &root)?;
        bookmarks.remove(&request.position)?;
        bookmarks_file::save(&self.repository, &root, &bookmarks)
    }
}
