use std::sync::{Arc, Mutex};

use jade_notes::application::error::NotesError;
use jade_notes::application::read_editor_settings::{
    ReadEditorSettings, ReadEditorSettingsRequest,
};
use jade_notes::application::set_editor_setting::{SetEditorSetting, SetEditorSettingRequest};
use jade_notes::domain::port::{DataFormatError, NoteRepositoryError};
use jade_notes::domain::value_object::{Data, EditorSettings};
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn reads_the_editor_settings_with_obsidian_defaults() {
    // Arrange
    let documents = ["custom", "malformed", "missing"];

    // Act
    let settings: Vec<(bool, bool, bool)> = documents
        .iter()
        .map(|document| {
            ReadEditorSettings::new(given_the_settings(document), given_the_documents())
                .execute(ReadEditorSettingsRequest {
                    vault_root: VAULT.to_string(),
                })
                .map(|settings: EditorSettings| {
                    (
                        settings.spellcheck(),
                        settings.vim_mode(),
                        settings.live_preview(),
                    )
                })
                .expect("settings are read")
        })
        .collect();

    // Assert
    assert_eq!(
        settings,
        vec![
            (false, true, false),
            (true, false, true),
            (true, false, true)
        ]
    );
}

#[test]
fn sets_an_editor_setting_keeping_the_other_settings() {
    // Arrange
    let mut repository = given_the_settings("custom");
    let written = expect_the_settings_are_written(&mut repository);

    // Act
    let result = SetEditorSetting::new(repository, given_the_documents())
        .execute(request("spellcheck", true));

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        written.lock().expect("lock").as_str(),
        "{\n  \"spellcheck\": true,\n  \"vimMode\": true,\n  \"livePreview\": false,\n  \"attachmentFolderPath\": \"./\"\n}\n"
    );
}

#[test]
fn refuses_unknown_editor_settings() {
    // Arrange
    let use_case = SetEditorSetting::new(MockNoteRepository::new(), MockDataFormat::new());

    // Act
    let result = use_case.execute(request("theme", true));

    // Assert
    assert_eq!(
        result,
        Err(NotesError::InvalidSettings("theme".to_string()))
    );
}

fn request(key: &str, enabled: bool) -> SetEditorSettingRequest {
    SetEditorSettingRequest {
        vault_root: VAULT.to_string(),
        key: key.to_string(),
        enabled,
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
            ("spellcheck".to_string(), Data::Boolean(false)),
            ("vimMode".to_string(), Data::Boolean(true)),
            ("livePreview".to_string(), Data::Boolean(false)),
            (
                "attachmentFolderPath".to_string(),
                Data::Text("./".to_string()),
            ),
        ])),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}
