use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{FileCatalog, Frontmatter, NoteSearch, SearchHit, SearchableNote};
use crate::domain::value_object::SearchQuery;

pub struct SearchNotesRequest {
    pub vault_root: String,
    pub query: String,
}

pub struct SearchNotes<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SearchNotes<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SearchNotes<R, F> {
    type Request = SearchNotesRequest;
    type Response = Vec<SearchHit>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let query = SearchQuery::parse(&request.query)?;
        let notes: Vec<SearchableNote> = self
            .repository
            .notes(&root)?
            .into_iter()
            .map(|note| {
                let frontmatter = Frontmatter::split(note.content())
                    .yaml
                    .and_then(|yaml| self.format.parse(yaml).ok());
                SearchableNote {
                    tags: FileCatalog.tags(frontmatter.as_ref(), note.content()),
                    properties: frontmatter
                        .as_ref()
                        .and_then(|data| data.as_map())
                        .map(<[_]>::to_vec)
                        .unwrap_or_default(),
                    note,
                }
            })
            .collect();
        Ok(NoteSearch::default().search(&query, &notes))
    }
}
