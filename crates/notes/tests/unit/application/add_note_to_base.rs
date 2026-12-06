use std::sync::{Arc, Mutex};

use jade_notes::application::add_note_to_base::{AddNoteToBase, AddNoteToBaseRequest};
use jade_notes::application::error::NotesError;
use jade_notes::domain::port::DataFormatError;
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::{NoteMother, VAULT};

#[test]
fn creates_the_note_with_what_the_view_filters_require() {
    // Arrange
    let mut repository = given_the_base_exists();
    given_no_entry_exists(&mut repository, false);
    let written = expect_a_note_is_written(&mut repository);

    // Act
    let created = AddNoteToBase::new(repository, given_the_base_is_understood()).execute(request(
        "Bases/Cast.base",
        Some("Heroes"),
        "Ana",
    ));

    // Assert
    assert_eq!(created, Ok(NoteMother::path("Characters/Ana.md")));
    assert_eq!(
        *written.lock().expect("lock"),
        (
            "Characters/Ana.md".to_string(),
            "---\ntipo: héroe\n---\n".to_string()
        )
    );
}

#[test]
fn puts_the_note_next_to_the_base_when_no_folder_is_required() {
    // Arrange
    let mut repository = given_the_base_exists();
    given_no_entry_exists(&mut repository, false);
    let written = expect_a_note_is_written(&mut repository);

    // Act
    let created = AddNoteToBase::new(repository, given_the_base_is_understood()).execute(request(
        "Bases/Cast.base",
        None,
        "Idea",
    ));

    // Assert
    assert_eq!(created, Ok(NoteMother::path("Bases/Idea.md")));
    assert_eq!(
        *written.lock().expect("lock"),
        ("Bases/Idea.md".to_string(), String::new())
    );
}

#[test]
fn refuses_taken_names_other_files_and_malformed_bases() {
    // Arrange
    let mut taken = given_the_base_exists();
    given_no_entry_exists(&mut taken, true);
    let taken = AddNoteToBase::new(taken, given_the_base_is_understood());
    let not_a_base = AddNoteToBase::new(MockNoteRepository::new(), MockDataFormat::new());
    let mut malformed_format = MockDataFormat::new();
    malformed_format
        .expect_parse()
        .returning(|_| Err(DataFormatError("unclosed".to_string())));
    let malformed = AddNoteToBase::new(given_the_base_exists(), malformed_format);

    // Act
    let results = [
        taken.execute(request("Bases/Cast.base", Some("Heroes"), "Ana")),
        not_a_base.execute(request("Notes.md", None, "Ana")),
        malformed.execute(request("Bases/Cast.base", None, "Ana")),
    ];

    // Assert
    assert_eq!(
        results,
        [
            Err(NotesError::AlreadyExists(NoteMother::vault_path(
                "Characters/Ana.md"
            ))),
            Err(NotesError::InvalidPath("Notes.md".to_string())),
            Err(NotesError::InvalidBase("unclosed".to_string())),
        ]
    );
}

fn request(base: &str, view: Option<&str>, title: &str) -> AddNoteToBaseRequest {
    AddNoteToBaseRequest {
        vault_root: VAULT.to_string(),
        base: base.to_string(),
        view: view.map(str::to_string),
        title: title.to_string(),
    }
}

fn given_the_base_exists() -> MockNoteRepository {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == "Bases/Cast.base")
        .returning(|_, _| Ok("base".to_string()));
    repository
}

fn given_no_entry_exists(repository: &mut MockNoteRepository, exists: bool) {
    repository
        .expect_entry_exists()
        .returning(move |_, _| Ok(exists));
}

fn expect_a_note_is_written(repository: &mut MockNoteRepository) -> Arc<Mutex<(String, String)>> {
    let written = Arc::new(Mutex::new((String::new(), String::new())));
    let sink = Arc::clone(&written);
    repository
        .expect_write()
        .times(1)
        .returning(move |_, path, content| {
            *sink.lock().expect("lock") = (path.as_str().to_string(), content.to_string());
            Ok(())
        });
    written
}

fn given_the_base_is_understood() -> MockDataFormat {
    let text = |value: &str| Data::Text(value.to_string());
    let view = |name: &str, filters: Option<&str>| {
        let mut entries = vec![
            ("type".to_string(), text("table")),
            ("name".to_string(), text(name)),
        ];
        if let Some(filters) = filters {
            entries.push(("filters".to_string(), text(filters)));
        }
        Data::Map(entries)
    };
    let base = Data::Map(vec![(
        "views".to_string(),
        Data::List(vec![
            view("All", None),
            view(
                "Heroes",
                Some(r#"file.inFolder("Characters") && tipo == "héroe""#),
            ),
        ]),
    )]);
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(move |_| Ok(base.clone()));
    format
}
