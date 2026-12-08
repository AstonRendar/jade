use jade_shared::application::use_case::UseCase;

use super::available_path::available_path;
use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APP_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository, SystemTrash};
use crate::domain::value_object::{FilesAndLinks, TrashOption, VaultPath, VaultRoot};

const VAULT_TRASH: &str = ".trash";

pub struct DeleteEntryRequest {
    pub vault_root: String,
    pub path: String,
}

pub struct DeleteEntry<R, F, T> {
    repository: R,
    format: F,
    trash: T,
}

impl<R: NoteRepository, F: DataFormat, T: SystemTrash> DeleteEntry<R, F, T> {
    pub fn new(repository: R, format: F, trash: T) -> Self {
        Self {
            repository,
            format,
            trash,
        }
    }

    fn move_to_vault_trash(&self, root: &VaultRoot, path: &VaultPath) -> Result<(), NotesError> {
        let trash = VaultPath::parse(VAULT_TRASH)?;
        let target = available_path(&self.repository, root, Some(&trash), path.file_name())?;
        Ok(self.repository.rename(root, path, &target)?)
    }
}

impl<R: NoteRepository, F: DataFormat, T: SystemTrash> UseCase for DeleteEntry<R, F, T> {
    type Request = DeleteEntryRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let path = VaultPath::parse(&request.path)?;
        let settings = obsidian_settings::read(&self.repository, &self.format, &root, APP_SETTINGS);
        match FilesAndLinks::from_settings(&settings).trash() {
            TrashOption::None => Ok(self.repository.delete(&root, &path)?),
            TrashOption::Local => self.move_to_vault_trash(&root, &path),
            TrashOption::System => match self.trash.discard(&root, &path) {
                Ok(()) => Ok(()),
                Err(_) => self.move_to_vault_trash(&root, &path),
            },
        }
    }
}
