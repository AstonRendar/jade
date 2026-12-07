use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, COMMAND_PALETTE_SETTINGS};
use super::read_pinned_commands::PINNED_SETTING;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::Data;

pub struct SetPinnedCommandsRequest {
    pub vault_root: String,
    pub ids: Vec<String>,
}

pub struct SetPinnedCommands<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SetPinnedCommands<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SetPinnedCommands<R, F> {
    type Request = SetPinnedCommandsRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let mut pinned: Vec<Data> = Vec::new();
        for id in request.ids.iter().map(|id| id.trim()) {
            if id.is_empty() {
                return Err(NotesError::InvalidSettings(id.to_string()));
            }
            let id = Data::Text(id.to_string());
            if !pinned.contains(&id) {
                pinned.push(id);
            }
        }
        obsidian_settings::change(
            &self.repository,
            &self.format,
            &root,
            COMMAND_PALETTE_SETTINGS,
            PINNED_SETTING,
            Data::List(pinned),
        )
    }
}
