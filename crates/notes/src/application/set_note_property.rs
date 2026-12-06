use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::{Frontmatter, FrontmatterWriter};
use crate::domain::value_object::{Data, NotePath};

const NOTE_PREFIX: &str = "note.";
const COMPUTED_PREFIXES: [&str; 2] = ["file.", "formula."];

pub struct SetNotePropertyRequest {
    pub vault_root: String,
    pub path: String,
    pub key: String,
    pub value: Data,
}

pub struct SetNoteProperty<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SetNoteProperty<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SetNoteProperty<R, F> {
    type Request = SetNotePropertyRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let key = request
            .key
            .strip_prefix(NOTE_PREFIX)
            .unwrap_or(&request.key)
            .to_string();
        let invalid = || NotesError::InvalidProperty(request.key.clone());
        if key.trim().is_empty()
            || COMPUTED_PREFIXES
                .iter()
                .any(|prefix| key.starts_with(prefix))
        {
            return Err(invalid());
        }
        let root = vault_root(&request.vault_root)?;
        let path = NotePath::parse(&request.path)?;
        let content = self.repository.read(&root, &path)?;
        let mut properties = match Frontmatter::split(&content).yaml {
            None => Vec::new(),
            Some(yaml) => match self.format.parse(yaml) {
                Ok(Data::Map(properties)) => properties,
                Ok(Data::Null) => Vec::new(),
                _ => return Err(invalid()),
            },
        };
        match properties.iter_mut().find(|(name, _)| *name == key) {
            Some((_, value)) => *value = request.value,
            None => properties.push((key, request.value)),
        }
        let updated = FrontmatterWriter.write(&content, &properties);
        Ok(self.repository.write(&root, &path, &updated)?)
    }
}
