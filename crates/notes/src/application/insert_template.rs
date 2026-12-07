use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::templates_settings::TemplatesSettings;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{merge_properties, properties_of, Frontmatter, FrontmatterWriter};
use crate::domain::value_object::{CalendarDate, NotePath, VaultPath};

/// `at` and the returned `cursor` count UTF-16 units, as the editor does.
pub struct InsertTemplateRequest {
    pub vault_root: String,
    pub template: String,
    pub note: String,
    pub content: String,
    pub at: usize,
    pub date: String,
    pub time: (u32, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsertedTemplate {
    pub content: String,
    pub cursor: usize,
}

pub struct InsertTemplate<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> InsertTemplate<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for InsertTemplate<R, F> {
    type Request = InsertTemplateRequest;
    type Response = InsertedTemplate;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let note = NotePath::parse(&request.note)?;
        let date =
            CalendarDate::parse(&request.date).map_err(|error| NotesError::InvalidDate(error.0))?;
        let template = self
            .repository
            .read_text(&root, &VaultPath::parse(&request.template)?)?;
        let rendered = TemplatesSettings::read(&self.repository, &self.format, &root)
            .renderer()
            .render(&template, note.title(), date, request.time);
        let added = Frontmatter::split(&rendered);
        let current = Frontmatter::split(&request.content);
        let body_start = request.content.len() - current.body.len();
        let at = byte_index(&request.content, request.at).max(body_start);
        let (before, after) = request.content.split_at(at);
        let inserted = format!("{before}{}{after}", added.body);
        let content = match (
            properties_of(&self.format, current.yaml),
            properties_of(&self.format, added.yaml),
        ) {
            (Some(existing), Some(new)) if !new.is_empty() => {
                FrontmatterWriter.write(&inserted, &merge_properties(existing, new))
            }
            _ => inserted,
        };
        let cursor = content.len() - after.len();
        Ok(InsertedTemplate {
            cursor: content[..cursor].encode_utf16().count(),
            content,
        })
    }
}

fn byte_index(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (index, character) in text.char_indices() {
        if units >= utf16 {
            return index;
        }
        units += character.len_utf16();
    }
    text.len()
}
