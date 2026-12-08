use jade_notes::application::create_base::{CreateBase, CreateBaseRequest};
use jade_notes::application::create_folder::{CreateFolder, CreateFolderRequest};
use jade_notes::application::create_note::{CreateNote, CreateNoteRequest};
use jade_notes::application::error::NotesError;
use jade_shared::application::use_case::UseCase;
use mockall::predicate::eq;

use jade_notes::domain::port::NoteRepositoryError;
use jade_notes::domain::value_object::Data;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::{NoteMother, VAULT};

#[test]
fn creates_an_empty_note_inside_a_folder() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_entry_exists(&mut repository, false);
    expect_empty_note_written(&mut repository, "projects/Plan.md");

    // Act
    let created = CreateNote::new(repository, MockDataFormat::new())
        .execute(note_request(Some("projects"), "Plan"));

    // Assert
    assert_eq!(created, Ok(NoteMother::path("projects/Plan.md")));
}

#[test]
fn refuses_to_overwrite_an_existing_note() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_entry_exists(&mut repository, true);
    given_no_settings(&mut repository);

    // Act
    let result =
        CreateNote::new(repository, MockDataFormat::new()).execute(note_request(None, "Ideas"));

    // Assert
    assert_eq!(
        result,
        Err(NotesError::AlreadyExists(NoteMother::vault_path(
            "Ideas.md"
        )))
    );
}

#[test]
fn rejects_titles_with_separators() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_no_settings(&mut repository);

    // Act
    let result =
        CreateNote::new(repository, MockDataFormat::new()).execute(note_request(None, "a/b"));

    // Assert
    assert!(matches!(result, Err(NotesError::InvalidPath(_))));
}

#[test]
fn places_a_note_without_a_folder_where_new_notes_go() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_entry_exists(&mut repository, false);
    given_the_settings(&mut repository);
    expect_empty_note_written(&mut repository, "Lore/Ideas.md");

    // Act
    let created = CreateNote::new(repository, given_new_notes_go_next_to_the_current_one())
        .execute(CreateNoteRequest {
            from: Some("Lore/Torre.md".to_string()),
            ..note_request(None, "Ideas")
        });

    // Assert
    assert_eq!(created, Ok(NoteMother::path("Lore/Ideas.md")));
}

#[test]
fn creates_a_base_with_one_table_view() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_entry_exists(&mut repository, false);
    repository
        .expect_write_bytes()
        .withf(|_, path, content| {
            path.as_str() == "projects/Tasks.base"
                && content == b"views:\n  - type: table\n    name: Table\n"
        })
        .times(1)
        .returning(|_, _, _| Ok(()));

    // Act
    let created = CreateBase::new(repository).execute(base_request(Some("projects"), "Tasks.base"));

    // Assert
    assert_eq!(created, Ok(NoteMother::vault_path("projects/Tasks.base")));
}

#[test]
fn refuses_existing_bases_and_names_that_are_blank_or_nested() {
    // Arrange
    let mut existing = MockNoteRepository::new();
    given_entry_exists(&mut existing, true);

    // Act
    let taken = CreateBase::new(existing).execute(base_request(None, "Tasks"));
    let invalid: Vec<_> = [" ", ".base", "a/b"]
        .into_iter()
        .map(|name| CreateBase::new(MockNoteRepository::new()).execute(base_request(None, name)))
        .collect();

    // Assert
    assert_eq!(
        taken,
        Err(NotesError::AlreadyExists(NoteMother::vault_path(
            "Tasks.base"
        )))
    );
    assert!(invalid
        .iter()
        .all(|result| matches!(result, Err(NotesError::InvalidPath(_)))));
}

fn base_request(folder: Option<&str>, name: &str) -> CreateBaseRequest {
    CreateBaseRequest {
        vault_root: VAULT.to_string(),
        folder: folder.map(str::to_string),
        name: name.to_string(),
    }
}

#[test]
fn creates_a_folder() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_entry_exists(&mut repository, false);
    expect_folder_created(&mut repository, "projects/2026");

    // Act
    let created = CreateFolder::new(repository).execute(folder_request("projects/2026"));

    // Assert
    assert_eq!(created, Ok(NoteMother::vault_path("projects/2026")));
}

#[test]
fn refuses_to_create_an_existing_folder() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_entry_exists(&mut repository, true);

    // Act
    let result = CreateFolder::new(repository).execute(folder_request("projects"));

    // Assert
    assert_eq!(
        result,
        Err(NotesError::AlreadyExists(NoteMother::vault_path(
            "projects"
        )))
    );
}

fn note_request(folder: Option<&str>, title: &str) -> CreateNoteRequest {
    CreateNoteRequest {
        vault_root: VAULT.to_string(),
        folder: folder.map(str::to_string),
        title: title.to_string(),
        from: None,
    }
}

fn folder_request(path: &str) -> CreateFolderRequest {
    CreateFolderRequest {
        vault_root: VAULT.to_string(),
        path: path.to_string(),
    }
}

fn given_entry_exists(repository: &mut MockNoteRepository, exists: bool) {
    repository
        .expect_entry_exists()
        .returning(move |_, _| Ok(exists));
}

fn given_no_settings(repository: &mut MockNoteRepository) {
    repository
        .expect_read_text()
        .returning(|_, path| Err(NoteRepositoryError::NotFound(path.clone())));
}

fn given_the_settings(repository: &mut MockNoteRepository) {
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == ".obsidian/app.json")
        .returning(|_, _| Ok("settings".to_string()));
}

fn given_new_notes_go_next_to_the_current_one() -> MockDataFormat {
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(|_| {
        Ok(Data::Map(vec![(
            "newFileLocation".to_string(),
            Data::Text("current".to_string()),
        )]))
    });
    format
}

fn expect_empty_note_written(repository: &mut MockNoteRepository, path: &str) {
    repository
        .expect_write()
        .with(eq(NoteMother::root()), eq(NoteMother::path(path)), eq(""))
        .times(1)
        .returning(|_, _, _| Ok(()));
}

fn expect_folder_created(repository: &mut MockNoteRepository, path: &str) {
    repository
        .expect_create_folder()
        .with(eq(NoteMother::root()), eq(NoteMother::vault_path(path)))
        .times(1)
        .returning(|_, _| Ok(()));
}
