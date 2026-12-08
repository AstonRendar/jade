use std::sync::{Arc, Mutex};

use jade_notes::application::error::NotesError;
use jade_notes::application::read_files_and_links::{ReadFilesAndLinks, ReadFilesAndLinksRequest};
use jade_notes::application::set_files_and_links::{SetFilesAndLinks, SetFilesAndLinksRequest};
use jade_notes::application::write_link::{WriteLink, WriteLinkRequest};
use jade_notes::domain::model::{EntryKind, VaultEntry};
use jade_notes::domain::port::{DataFormatError, NoteRepositoryError};
use jade_notes::domain::value_object::{Data, LinkFormat, TrashOption, VaultPath};
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn reads_the_files_and_links_settings() {
    // Arrange
    let use_case = ReadFilesAndLinks::new(given_the_settings("custom"), given_the_documents());

    // Act
    let files = use_case
        .execute(ReadFilesAndLinksRequest {
            vault_root: VAULT.to_string(),
        })
        .expect("settings are read");

    // Assert
    assert_eq!(files.link_format(), LinkFormat::Absolute);
    assert_eq!(files.trash(), TrashOption::System);
}

#[test]
fn reads_defaults_when_the_settings_are_missing() {
    // Arrange
    let use_case = ReadFilesAndLinks::new(given_the_settings("missing"), given_the_documents());

    // Act
    let files = use_case
        .execute(ReadFilesAndLinksRequest {
            vault_root: VAULT.to_string(),
        })
        .expect("settings are read");

    // Assert
    assert_eq!(files.link_format(), LinkFormat::Shortest);
}

#[test]
fn writes_every_setting_keeping_the_others() {
    // Arrange
    let mut repository = given_the_settings("custom");
    let written = expect_the_settings_are_written(&mut repository);

    // Act
    let result = SetFilesAndLinks::new(repository, given_the_documents()).execute(request());

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        written.lock().expect("lock").as_str(),
        "{\n  \"newLinkFormat\": \"relative\",\n  \"vimMode\": true,\n  \"newFileLocation\": \"folder\",\n  \"newFileFolderPath\": \"Inbox\",\n  \"useMarkdownLinks\": false,\n  \"attachmentFolderPath\": \"./adjuntos\",\n  \"userIgnoreFilters\": [\n    \"Archive/\"\n  ],\n  \"trashOption\": \"local\"\n}\n"
    );
}

#[test]
fn refuses_unknown_options() {
    // Arrange
    let requests = [
        SetFilesAndLinksRequest {
            new_file_location: "desk".to_string(),
            ..request()
        },
        SetFilesAndLinksRequest {
            link_format: "fancy".to_string(),
            ..request()
        },
        SetFilesAndLinksRequest {
            trash: "shredder".to_string(),
            ..request()
        },
    ];

    // Act
    let results: Vec<_> = requests
        .into_iter()
        .map(|request| {
            SetFilesAndLinks::new(MockNoteRepository::new(), MockDataFormat::new()).execute(request)
        })
        .collect();

    // Assert
    assert_eq!(
        results,
        vec![
            Err(NotesError::InvalidSettings("desk".to_string())),
            Err(NotesError::InvalidSettings("fancy".to_string())),
            Err(NotesError::InvalidSettings("shredder".to_string())),
        ]
    );
}

#[test]
fn refuses_a_new_note_folder_outside_the_vault() {
    // Arrange
    let use_case = SetFilesAndLinks::new(MockNoteRepository::new(), MockDataFormat::new());

    // Act
    let result = use_case.execute(SetFilesAndLinksRequest {
        new_file_folder: "../out".to_string(),
        ..request()
    });

    // Assert
    assert!(matches!(result, Err(NotesError::InvalidPath(_))));
}

#[test]
fn writes_new_links_in_the_configured_format() {
    // Arrange
    let mut repository = given_the_settings("custom");
    given_the_vault_lists(&mut repository, &["Viajes/Roma.md", "Diario/hoy.md"]);

    // Act
    let link = WriteLink::new(repository, given_the_documents())
        .execute(link_request("Diario/hoy.md", "Viajes/Roma.md"));

    // Assert
    assert_eq!(link, Ok("[[Viajes/Roma]]".to_string()));
}

#[test]
fn refuses_paths_outside_the_vault() {
    // Arrange
    let use_case = WriteLink::new(MockNoteRepository::new(), MockDataFormat::new());

    // Act
    let link = use_case.execute(link_request("hoy.md", "../Roma.md"));

    // Assert
    assert!(matches!(link, Err(NotesError::InvalidPath(_))));
}

fn link_request(from: &str, target: &str) -> WriteLinkRequest {
    WriteLinkRequest {
        vault_root: VAULT.to_string(),
        from: from.to_string(),
        target: target.to_string(),
        embed: false,
    }
}

fn request() -> SetFilesAndLinksRequest {
    SetFilesAndLinksRequest {
        vault_root: VAULT.to_string(),
        new_file_location: "folder".to_string(),
        new_file_folder: "/Inbox/".to_string(),
        link_format: "relative".to_string(),
        markdown_links: false,
        attachment_folder: " ./adjuntos ".to_string(),
        excluded: vec![" Archive/ ".to_string(), "  ".to_string()],
        trash: "local".to_string(),
    }
}

fn given_the_settings(document: &'static str) -> MockNoteRepository {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == ".obsidian/app.json")
        .returning(move |_, path| match document {
            "missing" => Err(NoteRepositoryError::NotFound(path.clone())),
            text => Ok(text.to_string()),
        });
    repository
}

fn given_the_vault_lists(repository: &mut MockNoteRepository, files: &'static [&'static str]) {
    repository.expect_list().returning(move |_| {
        Ok(files
            .iter()
            .map(|file| VaultEntry {
                path: VaultPath::parse(file).expect("valid"),
                kind: EntryKind::Note,
            })
            .collect())
    });
}

fn expect_the_settings_are_written(repository: &mut MockNoteRepository) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .times(1)
        .returning(move |_, _, content| {
            *sink.lock().expect("lock") = String::from_utf8_lossy(content).into_owned();
            Ok(())
        });
    written
}

fn given_the_documents() -> MockDataFormat {
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(|text| match text {
        "custom" => Ok(Data::Map(vec![
            (
                "newLinkFormat".to_string(),
                Data::Text("absolute".to_string()),
            ),
            ("vimMode".to_string(), Data::Boolean(true)),
        ])),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}
