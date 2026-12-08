use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings;
use crate::domain::model::{EntryKind, Note};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{Mention, MentionFinder};
use crate::domain::value_object::NotePath;

pub struct FindOutgoingMentionsRequest {
    pub vault_root: String,
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutgoingMention {
    pub target: NotePath,
    pub mention: Mention,
    pub text: String,
    pub link: String,
}

pub struct FindOutgoingMentions<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> FindOutgoingMentions<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for FindOutgoingMentions<R, F> {
    type Request = FindOutgoingMentionsRequest;
    type Response = Vec<OutgoingMention>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let note = Note::new(NotePath::parse(&request.path)?, request.content);
        let paths: Vec<NotePath> = self
            .repository
            .list(&root)?
            .into_iter()
            .filter(|entry| entry.kind == EntryKind::Note)
            .filter_map(|entry| NotePath::from_vault_path(entry.path).ok())
            .collect();
        let writer = obsidian_settings::link_writer(&self.repository, &self.format, &root)?;
        Ok(MentionFinder
            .outgoing(&note, &paths)
            .into_iter()
            .map(|(target, mention)| {
                let text = note.content()[mention.span.clone()].to_string();
                OutgoingMention {
                    link: writer.write(
                        note.path().as_vault_path(),
                        target.as_vault_path(),
                        Some(&text),
                        false,
                    ),
                    text,
                    target,
                    mention,
                }
            })
            .collect())
    }
}
