use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APP_SETTINGS};
use super::read_properties_display::DISPLAY_SETTING;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::{Data, PropertiesDisplay};

pub struct SetPropertiesDisplayRequest {
    pub vault_root: String,
    pub mode: String,
}

pub struct SetPropertiesDisplay<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SetPropertiesDisplay<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SetPropertiesDisplay<R, F> {
    type Request = SetPropertiesDisplayRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let display = PropertiesDisplay::from_name(&request.mode)
            .ok_or(NotesError::InvalidSettings(request.mode))?;
        let root = vault_root(&request.vault_root)?;
        obsidian_settings::change(
            &self.repository,
            &self.format,
            &root,
            APP_SETTINGS,
            DISPLAY_SETTING,
            Data::Text(display.name().to_string()),
        )
    }
}
