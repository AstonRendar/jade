use std::sync::{Arc, Mutex};

use jade_notes::application::error::NotesError;
use jade_notes::application::read_pinned_commands::{
    ReadPinnedCommands, ReadPinnedCommandsRequest,
};
use jade_notes::application::set_pinned_commands::{SetPinnedCommands, SetPinnedCommandsRequest};
use jade_notes::domain::port::{DataFormatError, NoteRepositoryError};
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

const SETTINGS: &str = ".obsidian/command-palette.json";

#[test]
fn reads_the_pinned_commands_from_obsidian_settings() {
    // Arrange
    let documents = ["pinned", "malformed", "", "missing"];

    // Act
    let pinned: Vec<_> = documents
        .iter()
        .map(|document| {
            ReadPinnedCommands::new(
                given_the_settings(document),
                given_the_documents_are_understood(),
            )
            .execute(ReadPinnedCommandsRequest {
                vault_root: VAULT.to_string(),
            })
        })
        .collect();

    // Assert
    assert_eq!(
        pinned,
        vec![
            Ok(vec!["switcher:open".to_string()]),
            Ok(Vec::new()),
            Ok(Vec::new()),
            Ok(Vec::new())
        ]
    );
}

#[test]
fn pins_commands_once_keeping_the_other_settings() {
    // Arrange
    let mut existing = given_the_settings("pinned");
    let rewritten = expect_the_settings_are_written(&mut existing);
    let mut missing = given_the_settings("missing");
    let created = expect_the_settings_are_written(&mut missing);

    // Act
    let results = [
        SetPinnedCommands::new(existing, given_the_documents_are_understood()).execute(request(&[
            "app:open-settings",
            "switcher:open",
            "app:open-settings",
        ])),
        SetPinnedCommands::new(missing, given_the_documents_are_understood()).execute(request(&[])),
    ];

    // Assert
    assert_eq!(results, [Ok(()), Ok(())]);
    assert_eq!(
        rewritten.lock().expect("lock").as_str(),
        "{\n  \"pinned\": [\n    \"app:open-settings\",\n    \"switcher:open\"\n  ],\n  \"other\": true\n}\n"
    );
    assert_eq!(
        created.lock().expect("lock").as_str(),
        "{\n  \"pinned\": []\n}\n"
    );
}

#[test]
fn refuses_blank_commands_and_malformed_settings() {
    // Arrange
    let blank = SetPinnedCommands::new(MockNoteRepository::new(), MockDataFormat::new());
    let malformed = SetPinnedCommands::new(
        given_the_settings("malformed"),
        given_the_documents_are_understood(),
    );

    // Act
    let results = [
        blank.execute(request(&[" "])),
        malformed.execute(request(&["switcher:open"])),
    ];

    // Assert
    assert_eq!(
        results,
        [
            Err(NotesError::InvalidSettings(String::new())),
            Err(NotesError::InvalidSettings(SETTINGS.to_string()))
        ]
    );
}

fn request(ids: &[&str]) -> SetPinnedCommandsRequest {
    SetPinnedCommandsRequest {
        vault_root: VAULT.to_string(),
        ids: ids.iter().map(|id| id.to_string()).collect(),
    }
}

fn given_the_settings(document: &'static str) -> MockNoteRepository {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == SETTINGS)
        .returning(move |_, path| match document {
            "missing" => Err(NoteRepositoryError::NotFound(path.clone())),
            text => Ok(text.to_string()),
        });
    repository
}

fn expect_the_settings_are_written(repository: &mut MockNoteRepository) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .withf(|_, path, _| path.as_str() == SETTINGS)
        .times(1)
        .returning(move |_, _, content| {
            *sink.lock().expect("lock") = String::from_utf8_lossy(content).into_owned();
            Ok(())
        });
    written
}

fn given_the_documents_are_understood() -> MockDataFormat {
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(|text| match text {
        "pinned" => Ok(Data::Map(vec![
            (
                "pinned".to_string(),
                Data::List(vec![
                    Data::Text("switcher:open".to_string()),
                    Data::Number(1.0),
                ]),
            ),
            ("other".to_string(), Data::Boolean(true)),
        ])),
        "" => Ok(Data::Null),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}
