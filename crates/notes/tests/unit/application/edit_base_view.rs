use std::sync::{Arc, Mutex};

use jade_notes::application::edit_base_view::{EditBaseView, EditBaseViewRequest};
use jade_notes::application::error::NotesError;
use jade_notes::domain::model::{FilterSettings, ViewEdit, ViewSettings};
use jade_notes::domain::port::DataFormatError;
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn writes_the_edited_views_back_to_the_base() {
    // Arrange
    let mut repository = given_the_base_contains("views");
    let written = expect_the_base_is_written(&mut repository);

    // Act
    let shown = EditBaseView::new(repository, given_the_documents_are_understood())
        .execute(request("Index.base", 0, ViewEdit::Add(list_view())));

    // Assert
    assert_eq!(shown, Ok(1));
    assert_eq!(
        written.lock().expect("lock").as_str(),
        "views:\n  - type: table\n    name: Main\n  - type: list\n    name: Names\n    order:\n      - file.basename\n"
    );
}

#[test]
fn refuses_files_that_are_not_bases_and_invalid_edits() {
    // Arrange
    let not_a_base = EditBaseView::new(MockNoteRepository::new(), MockDataFormat::new());
    let malformed = EditBaseView::new(
        given_the_base_contains("malformed"),
        given_the_documents_are_understood(),
    );
    let missing_view = EditBaseView::new(
        given_the_base_contains("views"),
        given_the_documents_are_understood(),
    );

    // Act
    let results = [
        not_a_base.execute(request(
            "Notes.md",
            0,
            ViewEdit::Duplicate("Copy".to_string()),
        )),
        malformed.execute(request(
            "Index.base",
            0,
            ViewEdit::Duplicate("Copy".to_string()),
        )),
        missing_view.execute(request(
            "Index.base",
            4,
            ViewEdit::Duplicate("Copy".to_string()),
        )),
    ];

    // Assert
    assert_eq!(
        results[0],
        Err(NotesError::InvalidPath("Notes.md".to_string()))
    );
    assert_eq!(
        results[1],
        Err(NotesError::InvalidBase("unclosed".to_string()))
    );
    assert!(matches!(results[2], Err(NotesError::InvalidBase(_))));
}

fn list_view() -> ViewSettings {
    ViewSettings {
        kind: "list".to_string(),
        name: "Names".to_string(),
        order: vec!["file.basename".to_string()],
        sort: Vec::new(),
        filters: FilterSettings::None,
        group_by: None,
        limit: None,
    }
}

fn request(path: &str, view: usize, edit: ViewEdit) -> EditBaseViewRequest {
    EditBaseViewRequest {
        vault_root: VAULT.to_string(),
        path: path.to_string(),
        view,
        edit,
    }
}

fn given_the_base_contains(text: &'static str) -> MockNoteRepository {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .returning(move |_, _| Ok(text.to_string()));
    repository
}

fn expect_the_base_is_written(repository: &mut MockNoteRepository) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .withf(|_, path, _| path.as_str() == "Index.base")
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
        "views" => Ok(Data::Map(vec![(
            "views".to_string(),
            Data::List(vec![Data::Map(vec![
                ("type".to_string(), Data::Text("table".to_string())),
                ("name".to_string(), Data::Text("Main".to_string())),
            ])]),
        )])),
        _ => Err(DataFormatError("unclosed".to_string())),
    });
    format
}
