use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, COMMAND_PALETTE_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::Data;

pub(crate) const PINNED_SETTING: &str = "pinned";

pub struct ReadPinnedCommandsRequest {
    pub vault_root: String,
}

pub struct ReadPinnedCommands<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ReadPinnedCommands<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ReadPinnedCommands<R, F> {
    type Request = ReadPinnedCommandsRequest;
    type Response = Vec<String>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let settings = obsidian_settings::read(
            &self.repository,
            &self.format,
            &root,
            COMMAND_PALETTE_SETTINGS,
        );
        Ok(settings
            .get(PINNED_SETTING)
            .and_then(Data::as_list)
            .unwrap_or_default()
            .iter()
            .filter_map(Data::as_text)
            .map(str::to_string)
            .collect())
    }
}
