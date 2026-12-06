use std::sync::{Arc, Mutex};

use jade_notes::application::add_bookmark::{AddBookmark, AddBookmarkRequest};
use jade_notes::application::error::NotesError;
use jade_notes::application::list_bookmarks::{ListBookmarks, ListBookmarksRequest};
use jade_notes::application::move_bookmark::{MoveBookmark, MoveBookmarkRequest};
use jade_notes::application::remove_bookmark::{RemoveBookmark, RemoveBookmarkRequest};
use jade_notes::domain::port::{DataFormatError, NoteRepositoryError};
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn lists_the_bookmarks_of_the_vault() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_the_bookmarks_file_contains(&mut repository, "two");

    // Act
    let items = ListBookmarks::new(repository, given_the_documents_are_understood())
        .execute(ListBookmarksRequest {
            vault_root: VAULT.to_string(),
        })
        .expect("bookmarks");

    // Assert
    let paths: Vec<_> = items.iter().map(|item| item.path.as_deref()).collect();
    assert_eq!(paths, [Some("a.md"), Some("b.md")]);
}

#[test]
fn without_a_bookmarks_file_there_are_none_and_adding_creates_it() {
    // Arrange
    let mut listing = MockNoteRepository::new();
    given_there_is_no_bookmarks_file(&mut listing);
    let mut adding = MockNoteRepository::new();
    given_there_is_no_bookmarks_file(&mut adding);
    let written = expect_the_bookmarks_file_is_written(&mut adding);

    // Act
    let items = ListBookmarks::new(listing, MockDataFormat::new()).execute(ListBookmarksRequest {
        vault_root: VAULT.to_string(),
    });
    let added = AddBookmark::new(adding, MockDataFormat::new()).execute(add(
        "file",
        "notes/a.md",
        Some("#Intro"),
    ));

    // Assert
    assert_eq!(items, Ok(Vec::new()));
    assert_eq!(added, Ok(()));
    assert_eq!(
        written.lock().expect("lock").as_str(),
        "{\n  \"items\": [\n    {\n      \"type\": \"file\",\n      \"ctime\": 1796000000000,\n      \"path\": \"notes/a.md\",\n      \"subpath\": \"#Intro\"\n    }\n  ]\n}\n"
    );
}

#[test]
fn removes_and_moves_bookmarks_keeping_the_rest_of_the_file() {
    // Arrange
    let mut removing = MockNoteRepository::new();
    given_the_bookmarks_file_contains(&mut removing, "two");
    let after_removal = expect_the_bookmarks_file_is_written(&mut removing);
    let mut moving = MockNoteRepository::new();
    given_the_bookmarks_file_contains(&mut moving, "two");
    let after_move = expect_the_bookmarks_file_is_written(&mut moving);

    // Act
    let removed = RemoveBookmark::new(removing, given_the_documents_are_understood()).execute(
        RemoveBookmarkRequest {
            vault_root: VAULT.to_string(),
            position: vec![0],
        },
    );
    let moved = MoveBookmark::new(moving, given_the_documents_are_understood()).execute(
        MoveBookmarkRequest {
            vault_root: VAULT.to_string(),
            from: vec![1],
            to: vec![0],
        },
    );

    // Assert
    assert_eq!((removed, moved), (Ok(()), Ok(())));
    let removal = after_removal.lock().expect("lock").clone();
    assert!(removal.contains("\"extra\": true") && !removal.contains("a.md"));
    let order = after_move.lock().expect("lock").clone();
    assert!(order.find("b.md") < order.find("a.md"), "{order}");
}

#[test]
fn refuses_unknown_kinds_blank_targets_and_bad_positions() {
    // Arrange
    let requests = [add("graph", "x", None), add("search", " ", None)];

    // Act
    let refused: Vec<_> = requests
        .into_iter()
        .map(|request| {
            AddBookmark::new(MockNoteRepository::new(), MockDataFormat::new()).execute(request)
        })
        .collect();
    let mut repository = MockNoteRepository::new();
    given_the_bookmarks_file_contains(&mut repository, "two");
    let missing = RemoveBookmark::new(repository, given_the_documents_are_understood()).execute(
        RemoveBookmarkRequest {
            vault_root: VAULT.to_string(),
            position: vec![5],
        },
    );

    // Assert
    assert!(refused
        .iter()
        .all(|result| matches!(result, Err(NotesError::InvalidBookmarks(_)))));
    assert!(matches!(missing, Err(NotesError::InvalidBookmarks(_))));
}

#[test]
fn leaves_a_malformed_bookmarks_file_untouched_and_reports_storage_failures() {
    // Arrange
    let mut malformed = MockNoteRepository::new();
    given_the_bookmarks_file_contains(&mut malformed, "malformed");
    let mut unreadable = MockNoteRepository::new();
    unreadable
        .expect_read_text()
        .returning(|_, _| Err(NoteRepositoryError::Io("denied".to_string())));

    // Act
    let from_malformed = AddBookmark::new(malformed, given_the_documents_are_understood())
        .execute(add("search", "jade", None));
    let from_unreadable =
        ListBookmarks::new(unreadable, MockDataFormat::new()).execute(ListBookmarksRequest {
            vault_root: VAULT.to_string(),
        });

    // Assert
    assert_eq!(
        from_malformed,
        Err(NotesError::InvalidBookmarks(
            ".obsidian/bookmarks.json".to_string()
        ))
    );
    assert_eq!(
        from_unreadable,
        Err(NotesError::Storage("denied".to_string()))
    );
}

fn add(kind: &str, target: &str, subpath: Option<&str>) -> AddBookmarkRequest {
    AddBookmarkRequest {
        vault_root: VAULT.to_string(),
        group: Vec::new(),
        kind: kind.to_string(),
        target: target.to_string(),
        subpath: subpath.map(str::to_string),
        ctime: 1_796_000_000_000.0,
    }
}

fn given_there_is_no_bookmarks_file(repository: &mut MockNoteRepository) {
    repository
        .expect_read_text()
        .returning(|_, path| Err(NoteRepositoryError::NotFound(path.clone())));
}

fn given_the_bookmarks_file_contains(repository: &mut MockNoteRepository, text: &'static str) {
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == ".obsidian/bookmarks.json")
        .returning(move |_, _| Ok(text.to_string()));
}

fn expect_the_bookmarks_file_is_written(repository: &mut MockNoteRepository) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .withf(|_, path, _| path.as_str() == ".obsidian/bookmarks.json")
        .times(1)
        .returning(move |_, _, content| {
            *sink.lock().expect("lock") = String::from_utf8_lossy(content).into_owned();
            Ok(())
        });
    written
}

fn given_the_documents_are_understood() -> MockDataFormat {
    let file = |path: &str| {
        Data::Map(vec![
            ("type".to_string(), Data::Text("file".to_string())),
            ("path".to_string(), Data::Text(path.to_string())),
        ])
    };
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(move |text| match text {
        "two" => Ok(Data::Map(vec![
            ("extra".to_string(), Data::Boolean(true)),
            (
                "items".to_string(),
                Data::List(vec![file("a.md"), file("b.md")]),
            ),
        ])),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}
