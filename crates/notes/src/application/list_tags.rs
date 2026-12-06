use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{FileCatalog, Frontmatter};

pub struct ListTagsRequest {
    pub vault_root: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagSummary {
    pub name: String,
    pub count: usize,
}

pub struct ListTags<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ListTags<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ListTags<R, F> {
    type Request = ListTagsRequest;
    type Response = Vec<TagSummary>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let mut notes = self.repository.notes(&root)?;
        notes.sort_by(|a, b| a.path().as_str().cmp(b.path().as_str()));
        let mut summaries: Vec<TagSummary> = Vec::new();
        for note in notes {
            let frontmatter = Frontmatter::split(note.content())
                .yaml
                .and_then(|yaml| self.format.parse(yaml).ok());
            let mut seen: Vec<String> = Vec::new();
            for tag in FileCatalog.tags(frontmatter.as_ref(), note.content()) {
                let key = tag.to_lowercase();
                if seen.contains(&key) {
                    continue;
                }
                match summaries
                    .iter_mut()
                    .find(|summary| summary.name.to_lowercase() == key)
                {
                    Some(summary) => summary.count += 1,
                    None => summaries.push(TagSummary {
                        name: tag,
                        count: 1,
                    }),
                }
                seen.push(key);
            }
        }
        summaries.sort_by_key(|summary| summary.name.to_lowercase());
        Ok(summaries)
    }
}
