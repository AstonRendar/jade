use std::sync::{Arc, Mutex};

use jade_notes::application::error::NotesError;
use jade_notes::application::set_note_property::{SetNoteProperty, SetNotePropertyRequest};
use jade_notes::domain::port::DataFormatError;
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

fn text(value: &str) -> Data {
    Data::Text(value.to_string())
}

fn request(key: &str, value: Data) -> SetNotePropertyRequest {
    SetNotePropertyRequest {
        vault_root: VAULT.to_string(),
        path: "Tareas/Torre.md".to_string(),
        key: key.to_string(),
        value,
    }
}

fn given_the_note_contains(content: &'static str) -> (MockNoteRepository, Arc<Mutex<String>>) {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read()
        .withf(|_, path| path.as_str() == "Tareas/Torre.md")
        .returning(move |_, _| Ok(content.to_string()));
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write()
        .withf(|_, path, _| path.as_str() == "Tareas/Torre.md")
        .returning(move |_, _, content| {
            *sink.lock().expect("lock") = content.to_string();
            Ok(())
        });
    (repository, written)
}

fn given_the_yaml_is_understood() -> MockDataFormat {
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(|yaml| match yaml {
        "estado: hecho\nprioridad: 2\n" => Ok(Data::Map(vec![
            ("estado".to_string(), text("hecho")),
            ("prioridad".to_string(), Data::Number(2.0)),
        ])),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}

#[test]
fn replaces_the_value_keeping_the_other_properties_and_the_body() {
    // Arrange
    let (repository, written) =
        given_the_note_contains("---\nestado: hecho\nprioridad: 2\n---\n# Torre\n");

    // Act
    let result = SetNoteProperty::new(repository, given_the_yaml_is_understood())
        .execute(request("note.estado", text("pendiente")));

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        written.lock().expect("lock").as_str(),
        "---\nestado: pendiente\nprioridad: 2\n---\n# Torre\n"
    );
}

#[test]
fn adds_the_property_to_a_note_without_it() {
    // Arrange
    let (repository, written) = given_the_note_contains("# Torre\n");

    // Act
    let result = SetNoteProperty::new(repository, given_the_yaml_is_understood())
        .execute(request("estado", text("hecho")));

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        written.lock().expect("lock").as_str(),
        "---\nestado: hecho\n---\n# Torre\n"
    );
}

#[test]
fn refuses_computed_keys_and_malformed_properties() {
    // Arrange
    let mut untouched = MockNoteRepository::new();
    untouched.expect_write().never();
    let (malformed, _) = given_the_note_contains("---\n: [\n---\n");

    // Act
    let computed = SetNoteProperty::new(untouched, given_the_yaml_is_understood())
        .execute(request("file.name", text("x")));
    let broken = SetNoteProperty::new(malformed, given_the_yaml_is_understood())
        .execute(request("estado", text("x")));

    // Assert
    assert_eq!(
        computed,
        Err(NotesError::InvalidProperty("file.name".to_string()))
    );
    assert_eq!(
        broken,
        Err(NotesError::InvalidProperty("estado".to_string()))
    );
}
