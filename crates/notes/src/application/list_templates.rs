use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::templates_settings::TemplatesSettings;
use crate::domain::model::EntryKind;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::NotePath;

pub struct ListTemplatesRequest {
    pub vault_root: String,
}

pub struct ListTemplates<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ListTemplates<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ListTemplates<R, F> {
    type Request = ListTemplatesRequest;
    type Response = Vec<NotePath>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let settings = TemplatesSettings::read(&self.repository, &self.format, &root);
        let Some(folder) = settings.folder() else {
            return Ok(Vec::new());
        };
        let mut templates: Vec<NotePath> = self
            .repository
            .list(&root)?
            .into_iter()
            .filter(|entry| entry.kind == EntryKind::Note && entry.path.is_within(&folder))
            .filter_map(|entry| NotePath::from_vault_path(entry.path).ok())
            .collect();
        templates.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        Ok(templates)
    }
}
