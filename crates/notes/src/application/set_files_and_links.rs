use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, APP_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::{
    FilesAndLinks, LinkFormat, NewFileLocation, TrashOption, VaultPath,
};

const FOLDER_LOCATION: &str = "folder";

pub struct SetFilesAndLinksRequest {
    pub vault_root: String,
    pub new_file_location: String,
    pub new_file_folder: String,
    pub link_format: String,
    pub markdown_links: bool,
    pub attachment_folder: String,
    pub excluded: Vec<String>,
    pub trash: String,
}

pub struct SetFilesAndLinks<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SetFilesAndLinks<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SetFilesAndLinks<R, F> {
    type Request = SetFilesAndLinksRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let files = settings_of(&request)?;
        let root = vault_root(&request.vault_root)?;
        obsidian_settings::change_all(
            &self.repository,
            &self.format,
            &root,
            APP_SETTINGS,
            files.to_settings(),
        )
    }
}

fn settings_of(request: &SetFilesAndLinksRequest) -> Result<FilesAndLinks, NotesError> {
    if request.new_file_location == FOLDER_LOCATION {
        VaultPath::parse(request.new_file_folder.trim().trim_matches('/'))?;
    }
    let invalid = |value: &str| NotesError::InvalidSettings(value.to_string());
    Ok(FilesAndLinks::new(
        NewFileLocation::parse(&request.new_file_location, request.new_file_folder.trim())
            .ok_or_else(|| invalid(&request.new_file_location))?,
        LinkFormat::from_key(&request.link_format).ok_or_else(|| invalid(&request.link_format))?,
        request.markdown_links,
        request.attachment_folder.trim().to_string(),
        request
            .excluded
            .iter()
            .map(|filter| filter.trim())
            .filter(|filter| !filter.is_empty())
            .map(str::to_string)
            .collect(),
        TrashOption::from_key(&request.trash).ok_or_else(|| invalid(&request.trash))?,
    ))
}
