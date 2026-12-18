use std::sync::{Arc, Mutex};

use jade_notes::application::delete_workspace::{DeleteWorkspace, DeleteWorkspaceRequest};
use jade_notes::application::error::NotesError;
use jade_notes::application::list_workspaces::{
    ListWorkspaces, ListWorkspacesRequest, WorkspaceList,
};
use jade_notes::application::load_workspace::{LoadWorkspace, LoadWorkspaceRequest};
use jade_notes::application::save_workspace::{
    SaveWorkspace, SaveWorkspaceRequest, WorkspacePaneRequest,
};
use jade_notes::domain::model::{SplitDirection, WorkspaceLayout, WorkspacePane};
use jade_notes::domain::port::NoteRepositoryError;
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn saves_the_layout_under_a_name_and_makes_it_active() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_there_is_no_workspaces_file(&mut repository);
    let written = expect_the_workspaces_file_is_written(&mut repository);

    // Act
    let saved = SaveWorkspace::new(repository, MockDataFormat::new()).execute(save(
        " Writing ",
        vec![pane(&["a.md", "b.md"], Some("b.md"))],
    ));

    // Assert
    assert_eq!(saved, Ok(()));
    let json = written.lock().expect("lock").clone();
    assert!(json.contains("\"Writing\": {"));
    assert!(json.contains("\"file\": \"b.md\""));
    assert!(json.contains("\"currentTab\": 1"));
    assert!(json.contains("\"direction\": \"vertical\""));
    assert!(json.ends_with("\"active\": \"Writing\"\n}\n"));
}

#[test]
fn rejects_blank_names_unknown_directions_and_paths_outside_the_vault() {
    // Arrange
    let requests = vec![
        save("  ", vec![]),
        SaveWorkspaceRequest {
            direction: "diagonal".to_string(),
            ..save("Writing", vec![])
        },
        save("Writing", vec![pane(&["../outside.md"], None)]),
    ];

    // Act
    let results: Vec<Result<(), NotesError>> = requests
        .into_iter()
        .map(|request| {
            SaveWorkspace::new(MockNoteRepository::new(), MockDataFormat::new()).execute(request)
        })
        .collect();

    // Assert
    assert_eq!(
        results,
        vec![
            Err(NotesError::InvalidSettings("workspace name".to_string())),
            Err(NotesError::InvalidSettings("diagonal".to_string())),
            Err(NotesError::InvalidPath("../outside.md".to_string())),
        ]
    );
}

#[test]
fn lists_loads_and_deletes_saved_workspaces() {
    // Arrange
    let mut listing = MockNoteRepository::new();
    given_the_workspaces_file_exists(&mut listing);
    let mut loading = MockNoteRepository::new();
    given_the_workspaces_file_exists(&mut loading);
    let loaded_file = expect_the_workspaces_file_is_written(&mut loading);
    let mut deleting = MockNoteRepository::new();
    given_the_workspaces_file_exists(&mut deleting);
    let deleted_file = expect_the_workspaces_file_is_written(&mut deleting);

    // Act
    let list = ListWorkspaces::new(listing, given_the_documents_are_understood()).execute(
        ListWorkspacesRequest {
            vault_root: VAULT.to_string(),
        },
    );
    let layout = LoadWorkspace::new(loading, given_the_documents_are_understood()).execute(
        LoadWorkspaceRequest {
            vault_root: VAULT.to_string(),
            name: "Reading".to_string(),
        },
    );
    let deleted = DeleteWorkspace::new(deleting, given_the_documents_are_understood()).execute(
        DeleteWorkspaceRequest {
            vault_root: VAULT.to_string(),
            name: "Writing".to_string(),
        },
    );

    // Assert
    assert_eq!(
        list,
        Ok(WorkspaceList {
            names: vec!["Writing".to_string(), "Reading".to_string()],
            active: Some("Writing".to_string()),
        })
    );
    assert_eq!(
        layout,
        Ok(WorkspaceLayout {
            panes: vec![WorkspacePane {
                tabs: vec!["c.md".to_string()],
                selected: Some("c.md".to_string()),
                stacked: false,
            }],
            direction: SplitDirection::Row,
            active: 0,
        })
    );
    assert!(loaded_file
        .lock()
        .expect("lock")
        .contains("\"active\": \"Reading\""));
    assert_eq!(deleted, Ok(()));
    let remaining = deleted_file.lock().expect("lock").clone();
    assert!(!remaining.contains("Writing"));
    assert!(remaining.contains("Reading"));
}

#[test]
fn fails_to_load_or_delete_a_missing_workspace() {
    // Arrange
    let mut loading = MockNoteRepository::new();
    given_there_is_no_workspaces_file(&mut loading);
    let mut deleting = MockNoteRepository::new();
    given_there_is_no_workspaces_file(&mut deleting);

    // Act
    let loaded = LoadWorkspace::new(loading, MockDataFormat::new()).execute(LoadWorkspaceRequest {
        vault_root: VAULT.to_string(),
        name: "Nowhere".to_string(),
    });
    let deleted =
        DeleteWorkspace::new(deleting, MockDataFormat::new()).execute(DeleteWorkspaceRequest {
            vault_root: VAULT.to_string(),
            name: "Nowhere".to_string(),
        });

    // Assert
    let missing = NotesError::InvalidSettings("there is no workspace named Nowhere".to_string());
    assert_eq!(loaded.err(), Some(missing.clone()));
    assert_eq!(deleted, Err(missing));
}

fn given_there_is_no_workspaces_file(repository: &mut MockNoteRepository) {
    repository
        .expect_read_text()
        .returning(|_, path| Err(NoteRepositoryError::NotFound(path.clone())));
}

fn given_the_workspaces_file_exists(repository: &mut MockNoteRepository) {
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == ".obsidian/workspaces.json")
        .returning(|_, _| Ok("two workspaces".to_string()));
}

fn expect_the_workspaces_file_is_written(
    repository: &mut MockNoteRepository,
) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .withf(|_, path, _| path.as_str() == ".obsidian/workspaces.json")
        .times(1)
        .returning(move |_, _, content| {
            *sink.lock().expect("lock") = String::from_utf8_lossy(content).into_owned();
            Ok(())
        });
    written
}

fn given_the_documents_are_understood() -> MockDataFormat {
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(|_| {
        Ok(map(vec![
            (
                "workspaces",
                map(vec![
                    ("Writing", workspace("a.md")),
                    ("Reading", workspace("c.md")),
                ]),
            ),
            ("active", text("Writing")),
        ]))
    });
    format
}

fn workspace(file: &str) -> Data {
    map(vec![(
        "main",
        map(vec![
            ("type", text("split")),
            (
                "children",
                Data::List(vec![map(vec![
                    ("type", text("tabs")),
                    (
                        "children",
                        Data::List(vec![map(vec![
                            ("type", text("leaf")),
                            (
                                "state",
                                map(vec![
                                    ("type", text("markdown")),
                                    ("state", map(vec![("file", text(file))])),
                                ]),
                            ),
                        ])]),
                    ),
                ])]),
            ),
            ("direction", text("vertical")),
        ]),
    )])
}

fn save(name: &str, panes: Vec<WorkspacePaneRequest>) -> SaveWorkspaceRequest {
    SaveWorkspaceRequest {
        vault_root: VAULT.to_string(),
        name: name.to_string(),
        panes,
        direction: "row".to_string(),
        active: 0,
    }
}

fn pane(tabs: &[&str], selected: Option<&str>) -> WorkspacePaneRequest {
    WorkspacePaneRequest {
        tabs: tabs.iter().map(|tab| tab.to_string()).collect(),
        selected: selected.map(str::to_string),
        stacked: false,
    }
}

fn text(value: &str) -> Data {
    Data::Text(value.to_string())
}

fn map(entries: Vec<(&str, Data)>) -> Data {
    Data::Map(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}
