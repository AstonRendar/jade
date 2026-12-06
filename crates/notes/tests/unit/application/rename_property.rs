use jade_notes::application::error::NotesError;
use jade_notes::application::rename_property::{RenameProperty, RenamePropertyRequest};
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn refuses_a_blank_or_unchanged_name_without_touching_the_vault() {
    // Arrange
    let rename = |to: &str| {
        let mut repository = MockNoteRepository::new();
        repository.expect_notes().never();
        RenameProperty::new(repository, MockDataFormat::new()).execute(RenamePropertyRequest {
            vault_root: VAULT.to_string(),
            from: "estado".to_string(),
            to: to.to_string(),
        })
    };

    // Act
    let results = [rename(" "), rename("estado")];

    // Assert
    assert_eq!(
        results,
        [
            Err(NotesError::InvalidProperty(" ".to_string())),
            Err(NotesError::InvalidProperty("estado".to_string()))
        ]
    );
}
