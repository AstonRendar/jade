use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings;
use crate::domain::model::Note;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::MentionFinder;
use crate::domain::value_object::NotePath;

pub struct LinkMentionRequest {
    pub vault_root: String,
    pub source: String,
    pub target: String,
    pub start: usize,
}

pub struct LinkMention<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> LinkMention<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for LinkMention<R, F> {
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
        let link = obsidian_settings::link_writer(&self.repository, &self.format, &root)?.write(
            source.as_vault_path(),
            target.as_vault_path(),
            Some(&note.content()[mention.span.clone()]),
            false,
        );
        let mut content = note.content().to_string();
        content.replace_range(mention.span, &link);
        self.repository.write(&root, &source, &content)?;
        Ok(true)
    }
}
