use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::Note;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{
    merge_properties, properties_of, Frontmatter, FrontmatterWriter, LinkRewriter, NoteMove,
};
use crate::domain::value_object::NotePath;

pub struct MergeNoteRequest {
    pub vault_root: String,
    pub source: String,
    pub target: String,
}

pub struct MergeNote<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> MergeNote<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }

    fn merged(&self, target: &str, source: &str) -> String {
        let added = Frontmatter::split(source);
        let current = Frontmatter::split(target);
        let joined = match (target.trim_end(), added.body.trim()) {
            (kept, "") => format!("{kept}\n"),
            ("", body) => format!("{body}\n"),
            (kept, body) => format!("{kept}\n\n{body}\n"),
        };
        match (
            properties_of(&self.format, current.yaml),
            properties_of(&self.format, added.yaml),
        ) {
            (Some(existing), Some(new)) if !new.is_empty() => {
                FrontmatterWriter.write(&joined, &merge_properties(existing, new))
            }
            _ => joined,
        }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for MergeNote<R, F> {
    type Request = MergeNoteRequest;
    type Response = NotePath;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let source = NotePath::parse(&request.source)?;
        let target = NotePath::parse(&request.target)?;
        if source == target {
            return Err(NotesError::InvalidMove);
        }
        let source_content = self.repository.read(&root, &source)?;
        let target_content = self.merged(&self.repository.read(&root, &target)?, &source_content);
        let notes: Vec<Note> = self
            .repository
            .notes(&root)?
            .into_iter()
            .filter(|note| note.path() != &source)
            .map(|note| {
                if note.path() == &target {
                    Note::new(target.clone(), target_content.clone())
                } else {
                    note
                }
            })
            .collect();
        let mut before: Vec<NotePath> = notes.iter().map(|note| note.path().clone()).collect();
        before.push(source.clone());
        let moves = [NoteMove {
            from: source.clone(),
            to: target.clone(),
        }];
        for note in &notes {
            match LinkRewriter.rewrite(note.path(), note.content(), &moves, &before) {
                Some(content) => self.repository.write(&root, note.path(), &content)?,
                None if note.path() == &target => {
                    self.repository.write(&root, &target, &target_content)?
                }
                None => {}
            }
        }
        self.repository.delete(&root, source.as_vault_path())?;
        Ok(target)
    }
}
