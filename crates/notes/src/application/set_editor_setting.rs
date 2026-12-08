use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APP_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::{Data, EditorSetting};

pub struct SetEditorSettingRequest {
    pub vault_root: String,
    pub key: String,
    pub enabled: bool,
}

pub struct SetEditorSetting<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SetEditorSetting<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SetEditorSetting<R, F> {
    type Request = SetEditorSettingRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let setting = EditorSetting::from_key(&request.key)
            .ok_or(NotesError::InvalidSettings(request.key))?;
        let root = vault_root(&request.vault_root)?;
        obsidian_settings::change(
            &self.repository,
            &self.format,
            &root,
            APP_SETTINGS,
            setting.key(),
            Data::Boolean(request.enabled),
        )
    }
}
