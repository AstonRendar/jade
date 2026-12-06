use jade_shared::application::use_case::UseCase;

use super::bookmarks_file;
use super::error::{vault_root, NotesError};
use crate::domain::port::{DataFormat, NoteRepository};

pub struct MoveBookmarkRequest {
    pub vault_root: String,
    pub from: Vec<usize>,
    pub to: Vec<usize>,
}

pub struct MoveBookmark<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> MoveBookmark<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for MoveBookmark<R, F> {
    type Request = MoveBookmarkRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let mut bookmarks = bookmarks_file::load(&self.repository, &self.format, &root)?;
        bookmarks.move_to(&request.from, &request.to)?;
        bookmarks_file::save(&self.repository, &root, &bookmarks)
    }
}
