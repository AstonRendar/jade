use cucumber::{then, when};
use jade_notes::application::delete_workspace::{DeleteWorkspace, DeleteWorkspaceRequest};
use jade_notes::application::list_workspaces::{ListWorkspaces, ListWorkspacesRequest};
use jade_notes::application::load_workspace::{LoadWorkspace, LoadWorkspaceRequest};
use jade_notes::application::save_workspace::{
    SaveWorkspace, SaveWorkspaceRequest, WorkspacePaneRequest,
};
use jade_notes::domain::model::WorkspaceLayout;
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(expr = "the workspace {string} is saved with the panes {string} side by side")]
fn a_workspace_is_saved(world: &mut NotesWorld, name: String, panes: String) {
    SaveWorkspace::new(FsNoteRepository, YamlDataFormat)
        .execute(SaveWorkspaceRequest {
            vault_root: world.root(),
            name,
            panes: panes.split(" | ").map(pane).collect(),
            direction: "row".to_string(),
            active: 0,
        })
        .expect("the workspace is saved");
}

#[when(expr = "the workspace {string} is loaded")]
fn a_workspace_is_loaded(world: &mut NotesWorld, name: String) {
    world.workspace = Some(
        LoadWorkspace::new(FsNoteRepository, YamlDataFormat)
            .execute(LoadWorkspaceRequest {
                vault_root: world.root(),
                name,
            })
            .expect("the workspace is loaded"),
    );
}

#[when(expr = "the workspace {string} is deleted")]
fn a_workspace_is_deleted(world: &mut NotesWorld, name: String) {
    DeleteWorkspace::new(FsNoteRepository, YamlDataFormat)
        .execute(DeleteWorkspaceRequest {
            vault_root: world.root(),
            name,
        })
        .expect("the workspace is deleted");
}

#[then(expr = "the workspaces are {string} with {string} active")]
fn the_workspaces_are(world: &mut NotesWorld, names: String, active: String) {
    let list = ListWorkspaces::new(FsNoteRepository, YamlDataFormat)
        .execute(ListWorkspacesRequest {
            vault_root: world.root(),
        })
        .expect("the workspaces are listed");
    assert_eq!((list.names.join(", "), list.active), (names, Some(active)));
}

#[then(expr = "the loaded panes are {string}")]
fn the_loaded_panes_are(world: &mut NotesWorld, panes: String) {
    let layout: &WorkspaceLayout = world.workspace.as_ref().expect("a workspace was loaded");
    let actual: Vec<String> = layout
        .panes
        .iter()
        .map(|pane| {
            format!(
                "{} > {}",
                pane.tabs.join(", "),
                pane.selected.clone().unwrap_or_default()
            )
        })
        .collect();
    assert_eq!(actual.join(" | "), panes);
}

fn pane(text: &str) -> WorkspacePaneRequest {
    let (tabs, selected) = text.split_once(" > ").unwrap_or((text, ""));
    WorkspacePaneRequest {
        tabs: tabs.split(", ").map(str::to_string).collect(),
        selected: Some(selected.to_string()).filter(|selected| !selected.is_empty()),
        stacked: false,
    }
}
