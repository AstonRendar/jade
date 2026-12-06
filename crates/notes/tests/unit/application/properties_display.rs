use std::sync::{Arc, Mutex};

use jade_notes::application::error::NotesError;
use jade_notes::application::read_properties_display::{
    ReadPropertiesDisplay, ReadPropertiesDisplayRequest,
};
use jade_notes::application::set_properties_display::{
    SetPropertiesDisplay, SetPropertiesDisplayRequest,
};
use jade_notes::domain::port::{DataFormatError, NoteRepositoryError};
use jade_notes::domain::value_object::{Data, PropertiesDisplay};
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn reads_the_display_from_the_app_settings() {
    // Arrange
    let documents = ["source", "malformed", "", "missing"];

    // Act
    let displays: Vec<_> = documents
        .iter()
        .map(|document| {
            ReadPropertiesDisplay::new(
                given_the_settings(document),
                given_the_documents_are_understood(),
            )
            .execute(ReadPropertiesDisplayRequest {
                vault_root: VAULT.to_string(),
            })
        })
        .collect();

    // Assert
    assert_eq!(
        displays,
        vec![
            Ok(PropertiesDisplay::Source),
            Ok(PropertiesDisplay::Visible),
            Ok(PropertiesDisplay::Visible),
            Ok(PropertiesDisplay::Visible)
        ]
    );
}

#[test]
fn sets_the_display_keeping_the_other_settings() {
    // Arrange
    let mut existing = given_the_settings("source");
    let rewritten = expect_the_settings_are_written(&mut existing);
    let mut missing = given_the_settings("missing");
    let created = expect_the_settings_are_written(&mut missing);

    // Act
    let results = [
        SetPropertiesDisplay::new(existing, given_the_documents_are_understood())
            .execute(request("hidden")),
        SetPropertiesDisplay::new(missing, given_the_documents_are_understood())
            .execute(request("hidden")),
    ];

    // Assert
    assert_eq!(results, [Ok(()), Ok(())]);
    assert_eq!(
        rewritten.lock().expect("lock").as_str(),
        "{\n  \"attachmentFolderPath\": \"./\",\n  \"propertiesInDocument\": \"hidden\"\n}\n"
    );
    assert_eq!(
        created.lock().expect("lock").as_str(),
        "{\n  \"propertiesInDocument\": \"hidden\"\n}\n"
    );
}

#[test]
fn refuses_unknown_displays_and_malformed_settings() {
    // Arrange
    let unknown = SetPropertiesDisplay::new(MockNoteRepository::new(), MockDataFormat::new());
    let malformed = SetPropertiesDisplay::new(
        given_the_settings("malformed"),
        given_the_documents_are_understood(),
    );

    // Act
    let results = [
        unknown.execute(request("sideways")),
        malformed.execute(request("hidden")),
    ];

    // Assert
    assert_eq!(
        results,
        [
            Err(NotesError::InvalidSettings("sideways".to_string())),
            Err(NotesError::InvalidSettings(
                ".obsidian/app.json".to_string()
            ))
        ]
    );
}

fn request(mode: &str) -> SetPropertiesDisplayRequest {
    SetPropertiesDisplayRequest {
        vault_root: VAULT.to_string(),
        mode: mode.to_string(),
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

fn expect_the_settings_are_written(repository: &mut MockNoteRepository) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .withf(|_, path, _| path.as_str() == ".obsidian/app.json")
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
        "source" => Ok(Data::Map(vec![
            (
                "attachmentFolderPath".to_string(),
                Data::Text("./".to_string()),
            ),
            (
                "propertiesInDocument".to_string(),
                Data::Text("source".to_string()),
            ),
        ])),
        "" => Ok(Data::Null),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}
