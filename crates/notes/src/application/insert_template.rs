use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::templates_settings::TemplatesSettings;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{Frontmatter, FrontmatterWriter};
use crate::domain::value_object::{CalendarDate, Data, NotePath, VaultPath};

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

    fn properties(&self, yaml: Option<&str>) -> Option<Vec<(String, Data)>> {
        match yaml.map(|yaml| self.format.parse(yaml)) {
            None | Some(Ok(Data::Null)) => Some(Vec::new()),
            Some(Ok(Data::Map(properties))) => Some(properties),
            Some(_) => None,
        }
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
        let content = match (self.properties(current.yaml), self.properties(added.yaml)) {
            (Some(existing), Some(new)) if !new.is_empty() => {
                FrontmatterWriter.write(&inserted, &merged(existing, new))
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

fn merged(mut existing: Vec<(String, Data)>, added: Vec<(String, Data)>) -> Vec<(String, Data)> {
    for (key, value) in added {
        match existing.iter_mut().find(|(name, _)| *name == key) {
            None => existing.push((key, value)),
            Some((_, Data::List(items))) => {
                if let Data::List(new) = value {
                    for item in new {
                        if !items.contains(&item) {
                            items.push(item);
                        }
                    }
                }
            }
            Some(_) => {}
        }
    }
    existing
}
