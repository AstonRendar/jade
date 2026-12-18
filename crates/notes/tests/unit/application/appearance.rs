use std::sync::{Arc, Mutex};

use jade_notes::application::error::NotesError;
use jade_notes::application::read_appearance::{
    AppearanceSettings, ReadAppearance, ReadAppearanceRequest,
};
use jade_notes::application::read_snippet::{ReadSnippet, ReadSnippetRequest};
use jade_notes::application::set_appearance::{SetAppearance, SetAppearanceRequest};
use jade_notes::domain::port::{DataFormatError, NoteRepositoryError};
use jade_notes::domain::value_object::{Appearance, Data};
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn reads_the_appearance_and_the_snippets_in_the_vault() {
    // Arrange
    let mut repository = given_the_appearance("custom");
    given_the_snippets_folder_holds(
        &mut repository,
        Some(&["wide.css", "notes.txt", "dark.css"]),
    );

    // Act
    let settings = ReadAppearance::new(repository, given_the_documents()).execute(read_request());

    // Assert
    assert_eq!(
        settings,
        Ok(AppearanceSettings {
            appearance: Appearance::new(18, "#7f6df2", ["", "", ""], vec!["wide".to_string()])
                .expect("valid"),
            snippets: vec!["wide".to_string(), "dark".to_string()],
        })
    );
}

#[test]
fn reads_the_defaults_without_settings_or_snippets() {
    // Arrange
    let mut repository = given_the_appearance("missing");
    given_the_snippets_folder_holds(&mut repository, None);

    // Act
    let settings = ReadAppearance::new(repository, given_the_documents()).execute(read_request());

    // Assert
    assert_eq!(
        settings,
        Ok(AppearanceSettings {
            appearance: Appearance::new(16, "", ["", "", ""], vec![]).expect("valid"),
            snippets: vec![],
        })
    );
}

#[test]
fn writes_the_appearance_keeping_the_other_keys() {
    // Arrange
    let mut repository = given_the_appearance("custom");
    let written = expect_the_appearance_is_written(&mut repository);

    // Act
    let result = SetAppearance::new(repository, given_the_documents()).execute(set_request());

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        written.lock().expect("lock").as_str(),
        "{\n  \"baseFontSize\": 20,\n  \"theme\": \"obsidian\",\n  \"accentColor\": \"#2f8f6a\",\n  \"enabledCssSnippets\": [\n    \"wide\"\n  ],\n  \"textFontFamily\": \"Georgia\",\n  \"monospaceFontFamily\": \"\",\n  \"interfaceFontFamily\": \"\"\n}\n"
    );
}

#[test]
fn refuses_invalid_appearance_values() {
    // Arrange
    let use_case = SetAppearance::new(MockNoteRepository::new(), MockDataFormat::new());

    // Act
    let result = use_case.execute(SetAppearanceRequest {
        font_size: 40,
        ..set_request()
    });

    // Assert
    assert!(matches!(result, Err(NotesError::InvalidSettings(_))));
}

#[test]
fn reads_a_snippet_and_refuses_names_outside_the_folder() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == ".obsidian/snippets/wide.css")
        .returning(|_, _| Ok(".markdown { max-width: none; }".to_string()));
    let use_case = ReadSnippet::new(repository);

    // Act
    let read = use_case.execute(snippet_request("wide"));
    let escaped = use_case.execute(snippet_request("../app"));

    // Assert
    assert_eq!(read, Ok(".markdown { max-width: none; }".to_string()));
    assert!(matches!(escaped, Err(NotesError::InvalidPath(_))));
}

fn read_request() -> ReadAppearanceRequest {
    ReadAppearanceRequest {
        vault_root: VAULT.to_string(),
    }
}

fn snippet_request(name: &str) -> ReadSnippetRequest {
    ReadSnippetRequest {
        vault_root: VAULT.to_string(),
        name: name.to_string(),
    }
}

fn set_request() -> SetAppearanceRequest {
    SetAppearanceRequest {
        vault_root: VAULT.to_string(),
        font_size: 20,
        accent_color: "#2F8F6A".to_string(),
        text_font: " Georgia ".to_string(),
        monospace_font: String::new(),
        interface_font: String::new(),
        enabled_snippets: vec!["wide".to_string()],
    }
}

fn given_the_appearance(document: &'static str) -> MockNoteRepository {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == ".obsidian/appearance.json")
        .returning(move |_, path| match document {
            "missing" => Err(NoteRepositoryError::NotFound(path.clone())),
            text => Ok(text.to_string()),
        });
    repository
}

fn given_the_snippets_folder_holds(
    repository: &mut MockNoteRepository,
    files: Option<&'static [&'static str]>,
) {
    repository
        .expect_list_files()
        .withf(|_, folder| folder.as_str() == ".obsidian/snippets")
        .returning(move |_, folder| match files {
            Some(files) => Ok(files.iter().map(|file| file.to_string()).collect()),
            None => Err(NoteRepositoryError::NotFound(folder.clone())),
        });
}

fn expect_the_appearance_is_written(repository: &mut MockNoteRepository) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .withf(|_, path, _| path.as_str() == ".obsidian/appearance.json")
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
            ("baseFontSize".to_string(), Data::Number(18.0)),
            ("theme".to_string(), Data::Text("obsidian".to_string())),
            ("accentColor".to_string(), Data::Text("#7F6DF2".to_string())),
            (
                "enabledCssSnippets".to_string(),
                Data::List(vec![Data::Text("wide".to_string())]),
            ),
        ])),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}
