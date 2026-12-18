use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::workspaces_file;
use crate::domain::model::WorkspaceLayout;
use crate::domain::port::{DataFormat, NoteRepository};

pub struct LoadWorkspaceRequest {
    pub vault_root: String,
    pub name: String,
}

/// The layout saved under a name, which becomes the active workspace.
pub struct LoadWorkspace<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> LoadWorkspace<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for LoadWorkspace<R, F> {
    type Request = LoadWorkspaceRequest;
    type Response = WorkspaceLayout;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let mut workspaces = workspaces_file::load(&self.repository, &self.format, &root)?;
        let layout = workspaces.layout(&request.name)?;
        workspaces.set_active(&request.name)?;
        workspaces_file::save(&self.repository, &root, &workspaces)?;
        Ok(layout)
    }
}
