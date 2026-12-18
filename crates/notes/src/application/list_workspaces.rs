use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::workspaces_file;
use crate::domain::port::{DataFormat, NoteRepository};

pub struct ListWorkspacesRequest {
    pub vault_root: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceList {
    pub names: Vec<String>,
    pub active: Option<String>,
}

pub struct ListWorkspaces<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ListWorkspaces<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ListWorkspaces<R, F> {
    type Request = ListWorkspacesRequest;
    type Response = WorkspaceList;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let workspaces = workspaces_file::load(&self.repository, &self.format, &root)?;
        Ok(WorkspaceList {
            names: workspaces.names(),
            active: workspaces.active(),
        })
    }
}
