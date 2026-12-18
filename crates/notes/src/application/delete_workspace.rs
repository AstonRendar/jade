use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::workspaces_file;
use crate::domain::port::{DataFormat, NoteRepository};

pub struct DeleteWorkspaceRequest {
    pub vault_root: String,
    pub name: String,
}

pub struct DeleteWorkspace<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> DeleteWorkspace<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for DeleteWorkspace<R, F> {
    type Request = DeleteWorkspaceRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let mut workspaces = workspaces_file::load(&self.repository, &self.format, &root)?;
        workspaces.delete(&request.name)?;
        workspaces_file::save(&self.repository, &root, &workspaces)
    }
}
