use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::{EntryKind, Note};
use crate::domain::port::NoteRepository;
use crate::domain::service::{LinkResolver, MentionFinder};
use crate::domain::value_object::NotePath;

pub struct LinkMentionRequest {
    pub vault_root: String,
    pub source: String,
    pub target: String,
    pub start: usize,
}

pub struct LinkMention<R> {
    repository: R,
}

impl<R: NoteRepository> LinkMention<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: NoteRepository> UseCase for LinkMention<R> {
    type Request = LinkMentionRequest;
    type Response = bool;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let source = NotePath::parse(&request.source)?;
        let target = NotePath::parse(&request.target)?;
        let note = Note::new(source.clone(), self.repository.read(&root, &source)?);
        let Some(mention) = MentionFinder
            .in_note(target.title(), &note)
            .into_iter()
            .find(|mention| mention.span.start == request.start)
        else {
            return Ok(false);
        };
        let paths: Vec<NotePath> = self
            .repository
            .list(&root)?
            .into_iter()
            .filter(|entry| entry.kind == EntryKind::Note)
            .filter_map(|entry| NotePath::from_vault_path(entry.path).ok())
            .collect();
        let title = target.title();
        let reference = if LinkResolver::new(&paths).resolve(title).as_ref() == Some(&target) {
            title
        } else {
            target.without_extension()
        };
        let text = &note.content()[mention.span.clone()];
        let link = if text == reference {
            format!("[[{reference}]]")
        } else {
            format!("[[{reference}|{text}]]")
        };
        let mut content = note.content().to_string();
        content.replace_range(mention.span, &link);
        self.repository.write(&root, &source, &content)?;
        Ok(true)
    }
}
