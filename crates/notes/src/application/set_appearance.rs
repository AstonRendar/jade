use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APPEARANCE_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::Appearance;

pub struct SetAppearanceRequest {
    pub vault_root: String,
    pub font_size: u32,
    pub accent_color: String,
    pub text_font: String,
    pub monospace_font: String,
    pub interface_font: String,
    pub enabled_snippets: Vec<String>,
}

/// Writes the appearance keys Jade manages into `.obsidian/appearance.json`, keeping the others.
pub struct SetAppearance<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SetAppearance<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SetAppearance<R, F> {
    type Request = SetAppearanceRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let appearance = Appearance::new(
            request.font_size,
            &request.accent_color,
            [
                &request.text_font,
                &request.monospace_font,
                &request.interface_font,
            ],
            request.enabled_snippets,
        )
        .map_err(|error| NotesError::InvalidSettings(error.to_string()))?;
        let root = vault_root(&request.vault_root)?;
        obsidian_settings::change_all(
            &self.repository,
            &self.format,
            &root,
            APPEARANCE_SETTINGS,
            appearance.to_settings(),
        )
    }
}
