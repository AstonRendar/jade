use std::sync::{Arc, Mutex};

use jade_notes::application::create_canvas::{CreateCanvas, CreateCanvasRequest};
use jade_notes::application::error::NotesError;
use jade_notes::application::read_canvas::{ReadCanvas, ReadCanvasRequest};
use jade_notes::application::save_canvas::{
    CanvasEdgeRequest, CanvasNodeRequest, SaveCanvas, SaveCanvasRequest,
};
use jade_notes::domain::model::CanvasNodeKind;
use jade_notes::domain::port::{DataFormatError, NoteRepositoryError};
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

const BOARD: &str = "Ideas/Board.canvas";

#[test]
fn reads_the_nodes_and_edges_of_a_canvas() {
    // Arrange
    let use_case = ReadCanvas::new(given_the_canvas("board"), given_the_documents());

    // Act
    let canvas = use_case
        .execute(read_request(BOARD))
        .expect("canvas is read");

    // Assert
    assert_eq!(
        canvas.nodes[0].kind,
        CanvasNodeKind::Text {
            text: "Hi".to_string()
        }
    );
    assert!(canvas.edges.is_empty());
}

#[test]
fn an_empty_canvas_file_has_no_nodes() {
    // Arrange
    let use_case = ReadCanvas::new(given_the_canvas(""), MockDataFormat::new());

    // Act
    let canvas = use_case
        .execute(read_request(BOARD))
        .expect("canvas is read");

    // Assert
    assert!(canvas.nodes.is_empty());
}

#[test]
fn reports_canvases_that_cannot_be_read() {
    // Arrange
    let use_case = ReadCanvas::new(given_the_canvas("broken"), given_the_documents());

    // Act
    let results = [
        use_case.execute(read_request(BOARD)),
        use_case.execute(read_request("Ideas/Board.md")),
    ];

    // Assert
    assert_eq!(
        results[0],
        Err(NotesError::InvalidCanvas("malformed".to_string()))
    );
    assert_eq!(
        results[1],
        Err(NotesError::InvalidPath("Ideas/Board.md".to_string()))
    );
}

#[test]
fn saves_the_nodes_and_edges_keeping_unknown_keys() {
    // Arrange
    let mut repository = given_the_canvas("board");
    let written = expect_the_canvas_is_written(&mut repository);

    // Act
    let result = SaveCanvas::new(repository, given_the_documents()).execute(SaveCanvasRequest {
        vault_root: VAULT.to_string(),
        path: BOARD.to_string(),
        nodes: vec![text_node("a", "Hello"), link_node("b")],
        edges: vec![CanvasEdgeRequest {
            id: "e".to_string(),
            from_node: "a".to_string(),
            from_side: Some("right".to_string()),
            to_node: "b".to_string(),
            to_side: Some("left".to_string()),
            label: None,
            color: None,
        }],
    });

    // Assert
    assert_eq!(result, Ok(()));
    let json = written.lock().expect("lock").clone();
    assert!(json.contains("\"text\": \"Hello\""), "{json}");
    assert!(json.contains("\"styleAttributes\": \"kept\""), "{json}");
    assert!(json.contains("\"url\": \"https://example.com\""), "{json}");
    assert!(json.contains("\"fromSide\": \"right\""), "{json}");
}

#[test]
fn saves_a_new_canvas_file() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .returning(|_, path| Err(NoteRepositoryError::NotFound(path.clone())));
    let written = expect_the_canvas_is_written(&mut repository);

    // Act
    let result = SaveCanvas::new(repository, MockDataFormat::new()).execute(SaveCanvasRequest {
        vault_root: VAULT.to_string(),
        path: BOARD.to_string(),
        nodes: vec![text_node("a", "Hi")],
        edges: vec![],
    });

    // Assert
    assert_eq!(result, Ok(()));
    assert!(written.lock().expect("lock").contains("\"id\": \"a\""));
}

#[test]
fn refuses_nodes_without_what_their_kind_needs() {
    // Arrange
    let use_case = SaveCanvas::new(given_the_canvas("board"), given_the_documents());
    let requests = [
        CanvasNodeRequest {
            kind: "file".to_string(),
            ..text_node("a", "")
        },
        CanvasNodeRequest {
            kind: "sticker".to_string(),
            ..text_node("a", "")
        },
    ];

    // Act
    let results: Vec<_> = requests
        .into_iter()
        .map(|node| {
            use_case.execute(SaveCanvasRequest {
                vault_root: VAULT.to_string(),
                path: BOARD.to_string(),
                nodes: vec![node],
                edges: vec![],
            })
        })
        .collect();

    // Assert
    assert_eq!(
        results,
        vec![
            Err(NotesError::InvalidCanvas("a file".to_string())),
            Err(NotesError::InvalidCanvas("sticker".to_string())),
        ]
    );
}

#[test]
fn creates_an_empty_canvas_unless_the_name_is_taken() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    repository
        .expect_entry_exists()
        .returning(|_, path| Ok(path.as_str() == "Ideas/Taken.canvas"));
    let written = expect_the_canvas_is_written(&mut repository);
    let use_case = CreateCanvas::new(repository);

    // Act
    let created = use_case.execute(create_request("Board"));
    let taken = use_case.execute(create_request("Taken.canvas"));
    let blank = use_case.execute(create_request(" "));

    // Assert
    assert_eq!(
        created.map(|path| path.as_str().to_string()),
        Ok(BOARD.to_string())
    );
    assert!(matches!(taken, Err(NotesError::AlreadyExists(_))));
    assert!(matches!(blank, Err(NotesError::InvalidPath(_))));
    assert_eq!(
        written.lock().expect("lock").as_str(),
        "{\n  \"nodes\": [],\n  \"edges\": []\n}\n"
    );
}

fn read_request(path: &str) -> ReadCanvasRequest {
    ReadCanvasRequest {
        vault_root: VAULT.to_string(),
        path: path.to_string(),
    }
}

fn create_request(name: &str) -> CreateCanvasRequest {
    CreateCanvasRequest {
        vault_root: VAULT.to_string(),
        folder: Some("Ideas".to_string()),
        name: name.to_string(),
    }
}

fn text_node(id: &str, text: &str) -> CanvasNodeRequest {
    CanvasNodeRequest {
        id: id.to_string(),
        kind: "text".to_string(),
        text: Some(text.to_string()),
        file: None,
        subpath: None,
        url: None,
        label: None,
        x: 0,
        y: 0,
        width: 250,
        height: 60,
        color: None,
    }
}

fn link_node(id: &str) -> CanvasNodeRequest {
    CanvasNodeRequest {
        kind: "link".to_string(),
        text: None,
        url: Some("https://example.com".to_string()),
        ..text_node(id, "")
    }
}

fn given_the_canvas(document: &'static str) -> MockNoteRepository {
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .withf(|_, path| path.as_str() == BOARD)
        .returning(move |_, _| Ok(document.to_string()));
    repository
}

fn expect_the_canvas_is_written(repository: &mut MockNoteRepository) -> Arc<Mutex<String>> {
    let written = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&written);
    repository
        .expect_write_bytes()
        .returning(move |_, _, content| {
            *sink.lock().expect("lock") = String::from_utf8_lossy(content).into_owned();
            Ok(())
        });
    written
}

fn given_the_documents() -> MockDataFormat {
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(|text| match text {
        "board" => Ok(Data::Map(vec![(
            "nodes".to_string(),
            Data::List(vec![Data::Map(vec![
                ("id".to_string(), Data::Text("a".to_string())),
                ("type".to_string(), Data::Text("text".to_string())),
                ("text".to_string(), Data::Text("Hi".to_string())),
                ("x".to_string(), Data::Number(0.0)),
                ("y".to_string(), Data::Number(0.0)),
                ("width".to_string(), Data::Number(250.0)),
                ("height".to_string(), Data::Number(60.0)),
                (
                    "styleAttributes".to_string(),
                    Data::Text("kept".to_string()),
                ),
            ])]),
        )])),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}
