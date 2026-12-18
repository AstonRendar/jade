use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::workspaces_file;
use crate::domain::model::{SplitDirection, WorkspaceLayout, WorkspacePane};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::VaultPath;

pub struct SaveWorkspaceRequest {
    pub vault_root: String,
    pub name: String,
    pub panes: Vec<WorkspacePaneRequest>,
    /// `row` (side by side) or `column`.
    pub direction: String,
    pub active: usize,
}

pub struct WorkspacePaneRequest {
    pub tabs: Vec<String>,
    pub selected: Option<String>,
    pub stacked: bool,
}

/// Saves the layout of the main area under a name in `.obsidian/workspaces.json`.
pub struct SaveWorkspace<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SaveWorkspace<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SaveWorkspace<R, F> {
    type Request = SaveWorkspaceRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let name = request.name.trim();
        if name.is_empty() {
            return Err(NotesError::InvalidSettings("workspace name".to_string()));
        }
        let layout = layout_of(request.panes, &request.direction, request.active)?;
        let mut workspaces = workspaces_file::load(&self.repository, &self.format, &root)?;
        workspaces.save(name, &layout);
        workspaces_file::save(&self.repository, &root, &workspaces)
    }
}

fn layout_of(
    panes: Vec<WorkspacePaneRequest>,
    direction: &str,
    active: usize,
) -> Result<WorkspaceLayout, NotesError> {
    let direction = match direction {
        "row" => SplitDirection::Row,
        "column" => SplitDirection::Column,
        other => return Err(NotesError::InvalidSettings(other.to_string())),
    };
    let panes = panes
        .into_iter()
        .map(|pane| {
            for path in pane.tabs.iter().chain(&pane.selected) {
                VaultPath::parse(path)?;
            }
            Ok(WorkspacePane {
                tabs: pane.tabs,
                selected: pane.selected,
                stacked: pane.stacked,
            })
        })
        .collect::<Result<Vec<_>, NotesError>>()?;
    Ok(WorkspaceLayout {
        active: active.min(panes.len().saturating_sub(1)),
        panes,
        direction,
    })
}
