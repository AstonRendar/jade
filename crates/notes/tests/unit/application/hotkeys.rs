use std::sync::{Arc, Mutex};

use jade_notes::application::error::NotesError;
use jade_notes::application::read_hotkeys::{CommandHotkeys, ReadHotkeys, ReadHotkeysRequest};
use jade_notes::application::set_hotkeys::{HotkeyRequest, SetHotkeys, SetHotkeysRequest};
use jade_notes::domain::port::DataFormatError;
use jade_notes::domain::value_object::{Data, Hotkey};
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn reads_the_hotkeys_of_each_command_skipping_invalid_ones() {
    // Arrange
    let use_case = ReadHotkeys::new(given_the_hotkeys_file(), given_the_documents());

    // Act
    let hotkeys = use_case.execute(ReadHotkeysRequest {
        vault_root: VAULT.to_string(),
    });

    // Assert
    assert_eq!(
        hotkeys,
        Ok(vec![
            CommandHotkeys {
                command: "editor:toggle-bold".to_string(),
                hotkeys: Vec::new(),
            },
            CommandHotkeys {
                command: "switcher:open".to_string(),
                hotkeys: vec![Hotkey::parse(&["Mod", "Shift"], "O").expect("hotkey")],
            },
        ])
    );
}

#[test]
fn sets_the_hotkeys_of_a_command_keeping_the_others() {
    // Arrange
    let mut repository = given_the_hotkeys_file();
    let written = expect_the_hotkeys_are_written(&mut repository);

    // Act
    let result = SetHotkeys::new(repository, given_the_documents()).execute(request(
        "editor:toggle-bold",
        Some(vec![HotkeyRequest {
            modifiers: vec!["Mod".to_string()],
            key: "B".to_string(),
        }]),
    ));

    // Assert
    assert_eq!(result, Ok(()));
    assert!(written.lock().expect("lock").contains(
        "\"editor:toggle-bold\": [\n    {\n      \"modifiers\": [\n        \"Mod\"\n      ],\n      \"key\": \"B\"\n    }\n  ]"
    ));
    assert!(written.lock().expect("lock").contains("\"switcher:open\""));
}

#[test]
fn restores_the_default_of_a_command_by_removing_it() {
    // Arrange
    let mut repository = given_the_hotkeys_file();
    let written = expect_the_hotkeys_are_written(&mut repository);

    // Act
    let result =
        SetHotkeys::new(repository, given_the_documents()).execute(request("switcher:open", None));

    // Assert
    assert_eq!(result, Ok(()));
    assert!(!written.lock().expect("lock").contains("switcher:open"));
}

#[test]
fn refuses_invalid_hotkeys_and_commands() {
    // Arrange
    let use_case = SetHotkeys::new(MockNoteRepository::new(), MockDataFormat::new());

    // Act
    let results = [
        use_case.execute(request(
            "switcher:open",
            Some(vec![HotkeyRequest {
                modifiers: vec!["Hyper".to_string()],
                key: "O".to_string(),
            }]),
        )),
        use_case.execute(request(" ", None)),
    ];

    // Assert
    assert_eq!(
        results,
        [
            Err(NotesError::InvalidSettings("Hyper+O".to_string())),
            Err(NotesError::InvalidSettings(" ".to_string()))
        ]
    );
}

fn request(command: &str, hotkeys: Option<Vec<HotkeyRequest>>) -> SetHotkeysRequest {
    SetHotkeysRequest {
        vault_root: VAULT.to_string(),
        command: command.to_string(),
        hotkeys,
    }
}

fn given_the_hotkeys_file() -> MockNoteRepository {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == ".obsidian/hotkeys.json")
        .returning(|_, _| Ok("hotkeys".to_string()));
    repository
}

fn expect_the_hotkeys_are_written(repository: &mut MockNoteRepository) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .withf(|_, path, _| path.as_str() == ".obsidian/hotkeys.json")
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
        "hotkeys" => Ok(Data::Map(vec![
            (
                "switcher:open".to_string(),
                Data::List(vec![
                    binding(&["Shift", "Mod"], "O"),
                    binding(&["Hyper"], "O"),
                ]),
            ),
            ("editor:toggle-bold".to_string(), Data::List(Vec::new())),
            ("broken".to_string(), Data::Text("Mod+B".to_string())),
        ])),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}

fn binding(modifiers: &[&str], key: &str) -> Data {
    Data::Map(vec![
        (
            "modifiers".to_string(),
            Data::List(
                modifiers
                    .iter()
                    .map(|modifier| Data::Text((*modifier).to_string()))
                    .collect(),
            ),
        ),
        ("key".to_string(), Data::Text(key.to_string())),
    ])
}
