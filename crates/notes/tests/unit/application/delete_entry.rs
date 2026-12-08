use jade_notes::application::delete_entry::{DeleteEntry, DeleteEntryRequest};
use jade_notes::application::error::NotesError;
use jade_notes::domain::port::{NoteRepositoryError, SystemTrashError};
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;
use mockall::predicate::eq;

use crate::support::mocks::{MockDataFormat, MockNoteRepository, MockSystemTrash};
use crate::support::mothers::{NoteMother, VAULT};

#[test]
fn deletes_an_entry_permanently_when_the_settings_say_so() {
    // Arrange
    let mut repository = given_the_settings();
    expect_deleted(&mut repository, "projects");

    // Act
    let result = DeleteEntry::new(
        repository,
        given_deleted_files_go("none"),
        MockSystemTrash::new(),
    )
    .execute(request("projects"));

    // Assert
    assert_eq!(result, Ok(()));
}

#[test]
fn reports_storage_failures() {
    // Arrange
    let mut repository = given_the_settings();
    repository
        .expect_delete()
        .returning(|_, _| Err(NoteRepositoryError::Io("disk full".to_string())));

    // Act
    let result = DeleteEntry::new(
        repository,
        given_deleted_files_go("none"),
        MockSystemTrash::new(),
    )
    .execute(request("projects"));

    // Assert
    assert_eq!(result, Err(NotesError::Storage("disk full".to_string())));
}

#[test]
fn moves_an_entry_to_the_system_trash_by_default() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .returning(|_, path| Err(NoteRepositoryError::NotFound(path.clone())));
    let mut trash = MockSystemTrash::new();
    trash
        .expect_discard()
        .with(
            eq(NoteMother::root()),
            eq(NoteMother::vault_path("Lore/Torre.md")),
        )
        .times(1)
        .returning(|_, _| Ok(()));

    // Act
    let result = DeleteEntry::new(repository, MockDataFormat::new(), trash)
        .execute(request("Lore/Torre.md"));

    // Assert
    assert_eq!(result, Ok(()));
}

#[test]
fn moves_an_entry_to_the_vault_trash_with_a_free_name() {
    // Arrange
    let mut repository = given_the_settings();
    given_the_vault_trash_holds(&mut repository, &[".trash/Torre.md"]);
    expect_moved(&mut repository, "Lore/Torre.md", ".trash/Torre 1.md");

    // Act
    let result = DeleteEntry::new(
        repository,
        given_deleted_files_go("local"),
        MockSystemTrash::new(),
    )
    .execute(request("Lore/Torre.md"));

    // Assert
    assert_eq!(result, Ok(()));
}

#[test]
fn falls_back_to_the_vault_trash_without_a_system_trash() {
    // Arrange
    let mut repository = given_the_settings();
    given_the_vault_trash_holds(&mut repository, &[]);
    expect_moved(&mut repository, "Lore", ".trash/Lore");
    let mut trash = MockSystemTrash::new();
    trash
        .expect_discard()
        .returning(|_, _| Err(SystemTrashError("no trash on this platform".to_string())));

    // Act
    let result = DeleteEntry::new(repository, given_deleted_files_go("system"), trash)
        .execute(request("Lore"));

    // Assert
    assert_eq!(result, Ok(()));
}

#[test]
fn rejects_invalid_paths() {
    // Arrange
    let use_case = DeleteEntry::new(
        MockNoteRepository::new(),
        MockDataFormat::new(),
        MockSystemTrash::new(),
    );

    // Act
    let result = use_case.execute(request("../outside"));

    // Assert
    assert!(matches!(result, Err(NotesError::InvalidPath(_))));
}

fn request(path: &str) -> DeleteEntryRequest {
    DeleteEntryRequest {
        vault_root: VAULT.to_string(),
        path: path.to_string(),
    }
}

fn given_the_settings() -> MockNoteRepository {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .returning(|_, _| Ok("settings".to_string()));
    repository
}

fn given_deleted_files_go(option: &'static str) -> MockDataFormat {
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(move |_| {
        Ok(Data::Map(vec![(
            "trashOption".to_string(),
            Data::Text(option.to_string()),
        )]))
    });
    format
}

fn given_the_vault_trash_holds(repository: &mut MockNoteRepository, paths: &'static [&str]) {
    repository
        .expect_entry_exists()
        .returning(move |_, path| Ok(paths.contains(&path.as_str())));
}

fn expect_deleted(repository: &mut MockNoteRepository, path: &str) {
    repository
        .expect_delete()
        .with(eq(NoteMother::root()), eq(NoteMother::vault_path(path)))
        .times(1)
        .returning(|_, _| Ok(()));
}

fn expect_moved(repository: &mut MockNoteRepository, from: &str, to: &str) {
    repository
        .expect_rename()
        .with(
            eq(NoteMother::root()),
            eq(NoteMother::vault_path(from)),
            eq(NoteMother::vault_path(to)),
        )
        .times(1)
        .returning(|_, _, _| Ok(()));
}
