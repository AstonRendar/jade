use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::NoteRepository;
use crate::domain::value_object::VaultPath;

const BASE_EXTENSION: &str = ".base";
const NEW_BASE: &str = "views:\n  - type: table\n    name: Table\n";

pub struct CreateBaseRequest {
    pub vault_root: String,
    pub folder: Option<String>,
    pub name: String,
}

pub struct CreateBase<R> {
    repository: R,
}

impl<R: NoteRepository> CreateBase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: NoteRepository> UseCase for CreateBase<R> {
    type Request = CreateBaseRequest;
    type Response = VaultPath;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let name = request.name.trim();
        let name = name.strip_suffix(BASE_EXTENSION).unwrap_or(name);
        if name.is_empty() || name.contains('/') {
            return Err(NotesError::InvalidPath(request.name));
        }
        let file = format!("{name}{BASE_EXTENSION}");
        let path = match request.folder.as_deref() {
            Some(folder) => VaultPath::parse(folder)?.join(&file)?,
            None => VaultPath::parse(&file)?,
        };
        if self.repository.entry_exists(&root, &path)? {
            return Err(NotesError::AlreadyExists(path));
        }
        self.repository
            .write_bytes(&root, &path, NEW_BASE.as_bytes())?;
        Ok(path)
    }
}
