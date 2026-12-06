use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{Frontmatter, FrontmatterWriter};
use crate::domain::value_object::Data;

pub struct RenamePropertyRequest {
    pub vault_root: String,
    pub from: String,
    pub to: String,
}

pub struct RenameProperty<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> RenameProperty<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for RenameProperty<R, F> {
    type Request = RenamePropertyRequest;
    type Response = usize;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let to = request.to.trim();
        if to.is_empty() || to == request.from {
            return Err(NotesError::InvalidProperty(request.to.clone()));
        }
        let root = vault_root(&request.vault_root)?;
        let mut renamed = 0;
        for note in self.repository.notes(&root)? {
            let Some(Ok(Data::Map(mut properties))) = Frontmatter::split(note.content())
                .yaml
                .map(|yaml| self.format.parse(yaml))
            else {
                continue;
            };
            if properties.iter().any(|(key, _)| key == to) {
                continue;
            }
            let Some((key, _)) = properties.iter_mut().find(|(key, _)| *key == request.from) else {
                continue;
            };
            *key = to.to_string();
            let updated = FrontmatterWriter.write(note.content(), &properties);
            self.repository.write(&root, note.path(), &updated)?;
            renamed += 1;
        }
        Ok(renamed)
    }
}
