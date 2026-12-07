use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APP_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::{Data, PropertiesDisplay};

pub(crate) const DISPLAY_SETTING: &str = "propertiesInDocument";

pub struct ReadPropertiesDisplayRequest {
    pub vault_root: String,
}

pub struct ReadPropertiesDisplay<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ReadPropertiesDisplay<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ReadPropertiesDisplay<R, F> {
    type Request = ReadPropertiesDisplayRequest;
    type Response = PropertiesDisplay;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let settings = obsidian_settings::read(&self.repository, &self.format, &root, APP_SETTINGS);
        Ok(PropertiesDisplay::from_setting(
            settings.get(DISPLAY_SETTING).and_then(Data::as_text),
        ))
    }
}
