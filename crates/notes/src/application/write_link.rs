use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::VaultPath;

pub struct WriteLinkRequest {
    pub vault_root: String,
    pub from: String,
    pub target: String,
    pub embed: bool,
}

pub struct WriteLink<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> WriteLink<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for WriteLink<R, F> {
    type Request = WriteLinkRequest;
    type Response = String;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let from = VaultPath::parse(&request.from)?;
        let target = VaultPath::parse(&request.target)?;
        Ok(
            obsidian_settings::link_writer(&self.repository, &self.format, &root)?.write(
                &from,
                &target,
                None,
                request.embed,
            ),
        )
    }
}
