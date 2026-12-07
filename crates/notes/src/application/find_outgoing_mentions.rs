use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::{EntryKind, Note};
use crate::domain::port::NoteRepository;
use crate::domain::service::{LinkResolver, Mention, MentionFinder};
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

pub struct FindOutgoingMentions<R> {
    repository: R,
}

impl<R: NoteRepository> FindOutgoingMentions<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: NoteRepository> UseCase for FindOutgoingMentions<R> {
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
        let resolver = LinkResolver::new(&paths);
        Ok(MentionFinder
            .outgoing(&note, &paths)
            .into_iter()
            .map(|(target, mention)| OutgoingMention {
                text: note.content()[mention.span.clone()].to_string(),
                link: mention.link(note.content(), resolver.reference(&target)),
                target,
                mention,
            })
            .collect())
    }
}
