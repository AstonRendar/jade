use std::cmp::Reverse;

use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings;
use crate::domain::model::Note;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{FileCatalog, Frontmatter, NoteSearch, SearchHit, SearchableNote};
use crate::domain::value_object::{fold, SearchQuery, VaultRoot};

pub struct SearchNotesRequest {
    pub vault_root: String,
    pub query: String,
    pub order: SearchOrder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOrder {
    FileName,
    FileNameReverse,
    ModifiedNewest,
    ModifiedOldest,
    CreatedNewest,
    CreatedOldest,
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
        let excluded = obsidian_settings::excluded_files(&self.repository, &self.format, &root);
        let included = self
            .repository
            .notes(&root)?
            .into_iter()
            .filter(|note| !excluded.excludes(note.path().as_str()))
            .collect();
        let notes: Vec<SearchableNote> = self
            .sorted(&root, included, request.order)?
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

impl<R: NoteRepository, F: DataFormat> SearchNotes<R, F> {
    fn sorted(
        &self,
        root: &VaultRoot,
        notes: Vec<Note>,
        order: SearchOrder,
    ) -> Result<Vec<Note>, NotesError> {
        let mut keyed = notes
            .into_iter()
            .map(|note| Ok((self.key(root, &note, order)?, note)))
            .collect::<Result<Vec<_>, NotesError>>()?;
        keyed.sort_by(|(left, _), (right, _)| left.cmp(right));
        Ok(keyed.into_iter().map(|(_, note)| note).collect())
    }

    fn key(
        &self,
        root: &VaultRoot,
        note: &Note,
        order: SearchOrder,
    ) -> Result<SortKey, NotesError> {
        let name = || fold(note.path().title());
        let metadata = || self.repository.metadata(root, note.path().as_vault_path());
        Ok(match order {
            SearchOrder::FileName => SortKey::Name(name()),
            SearchOrder::FileNameReverse => SortKey::ReverseName(Reverse(name())),
            SearchOrder::ModifiedNewest => SortKey::Time(-metadata()?.modified_ms),
            SearchOrder::ModifiedOldest => SortKey::Time(metadata()?.modified_ms),
            SearchOrder::CreatedNewest => SortKey::Time(-metadata()?.created_ms),
            SearchOrder::CreatedOldest => SortKey::Time(metadata()?.created_ms),
        })
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum SortKey {
    Name(String),
    ReverseName(Reverse<String>),
    Time(i64),
}
