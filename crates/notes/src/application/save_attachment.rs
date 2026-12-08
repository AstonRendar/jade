use jade_shared::application::use_case::UseCase;

use super::available_path::available_path;
use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APP_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::{AttachmentFolder, FilesAndLinks, VaultPath, VaultRoot};

pub struct SaveAttachmentRequest {
    pub vault_root: String,
    pub note: String,
    pub file_name: String,
    pub content: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedAttachment {
    pub path: VaultPath,
    pub link: String,
}

pub struct SaveAttachment<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SaveAttachment<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }

    fn attachment_folder(&self, root: &VaultRoot) -> AttachmentFolder {
        let settings = obsidian_settings::read(&self.repository, &self.format, root, APP_SETTINGS);
        AttachmentFolder::from_setting(Some(
            FilesAndLinks::from_settings(&settings).attachment_folder(),
        ))
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SaveAttachment<R, F> {
    type Request = SaveAttachmentRequest;
    type Response = SavedAttachment;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let note = VaultPath::parse(&request.note)?;
        let file_name = request.file_name.trim();
        if file_name.is_empty() || file_name.contains('/') {
            return Err(NotesError::InvalidPath(request.file_name));
        }
        let folder = self.attachment_folder(&root).folder_for(&note);
        let path = available_path(&self.repository, &root, folder.as_ref(), file_name)?;
        self.repository
            .write_bytes(&root, &path, &request.content)?;
        let link = obsidian_settings::link_writer(&self.repository, &self.format, &root)?
            .write(&note, &path, None, true);
        Ok(SavedAttachment { path, link })
    }
}
