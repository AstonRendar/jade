use jade_shared::application::use_case::UseCase;

use super::bookmarks_file;
use super::error::{vault_root, NotesError};
use crate::domain::model::NewBookmark;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::VaultPath;

pub struct AddBookmarkRequest {
    pub vault_root: String,
    pub group: Vec<usize>,
    pub kind: String,
    pub target: String,
    pub subpath: Option<String>,
    pub ctime: f64,
}

pub struct AddBookmark<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> AddBookmark<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for AddBookmark<R, F> {
    type Request = AddBookmarkRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let new = new_bookmark(&request)?;
        let mut bookmarks = bookmarks_file::load(&self.repository, &self.format, &root)?;
        bookmarks.add(&request.group, new, request.ctime)?;
        bookmarks_file::save(&self.repository, &root, &bookmarks)
    }
}

fn new_bookmark(request: &AddBookmarkRequest) -> Result<NewBookmark, NotesError> {
    let target = request.target.trim();
    if target.is_empty() {
        return Err(NotesError::InvalidBookmarks(request.kind.clone()));
    }
    match request.kind.as_str() {
        "file" => Ok(NewBookmark::File {
            path: VaultPath::parse(target)?.as_str().to_string(),
            subpath: request
                .subpath
                .clone()
                .filter(|subpath| !subpath.is_empty()),
        }),
        "folder" => Ok(NewBookmark::Folder {
            path: VaultPath::parse(target)?.as_str().to_string(),
        }),
        "search" => Ok(NewBookmark::Search {
            query: target.to_string(),
        }),
        "group" => Ok(NewBookmark::Group {
            title: target.to_string(),
        }),
        _ => Err(NotesError::InvalidBookmarks(request.kind.clone())),
    }
}
