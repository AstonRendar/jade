use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APPEARANCE_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository, NoteRepositoryError};
use crate::domain::value_object::{is_snippet_name, Appearance, VaultPath};

pub(crate) const SNIPPETS_FOLDER: &str = ".obsidian/snippets";
const SNIPPET_EXTENSION: &str = ".css";

pub struct ReadAppearanceRequest {
    pub vault_root: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppearanceSettings {
    pub appearance: Appearance,
    /// The CSS snippets in `.obsidian/snippets`, by name.
    pub snippets: Vec<String>,
}

pub struct ReadAppearance<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ReadAppearance<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ReadAppearance<R, F> {
    type Request = ReadAppearanceRequest;
    type Response = AppearanceSettings;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let settings =
            obsidian_settings::read(&self.repository, &self.format, &root, APPEARANCE_SETTINGS);
        let snippets = match self
            .repository
            .list_files(&root, &VaultPath::parse(SNIPPETS_FOLDER)?)
        {
            Ok(files) => files,
            Err(NoteRepositoryError::NotFound(_)) => Vec::new(),
            Err(error) => return Err(error.into()),
        };
        Ok(AppearanceSettings {
            appearance: Appearance::from_settings(&settings),
            snippets: snippets
                .iter()
                .filter_map(|file| file.strip_suffix(SNIPPET_EXTENSION))
                .filter(|name| is_snippet_name(name))
                .map(str::to_string)
                .collect(),
        })
    }
}

pub(crate) fn snippet_path(name: &str) -> Result<VaultPath, NotesError> {
    if !is_snippet_name(name) {
        return Err(NotesError::InvalidPath(name.to_string()));
    }
    Ok(VaultPath::parse(&format!(
        "{SNIPPETS_FOLDER}/{name}{SNIPPET_EXTENSION}"
    ))?)
}
