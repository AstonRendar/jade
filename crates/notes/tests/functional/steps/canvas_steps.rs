use cucumber::{then, when};
use jade_notes::application::create_canvas::{CreateCanvas, CreateCanvasRequest};
use jade_notes::application::read_canvas::{ReadCanvas, ReadCanvasRequest};
use jade_notes::application::save_canvas::{
    CanvasEdgeRequest, CanvasNodeRequest, SaveCanvas, SaveCanvasRequest,
};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(expr = "the canvas {string} is created")]
fn the_canvas_is_created(world: &mut NotesWorld, name: String) {
    CreateCanvas::new(FsNoteRepository)
        .execute(CreateCanvasRequest {
            vault_root: world.root(),
            folder: None,
            name,
        })
        .expect("the canvas is created");
}

#[when(expr = "a text card {string} linked to a card of the note {string} is saved in {string}")]
fn a_linked_card_is_saved(world: &mut NotesWorld, text: String, note: String, path: String) {
    save_linked_cards(world, text, note, path, "card".to_string());
}

#[when(
    expr = "a text card {string} linked to a card of the note {string} is saved in {string} as card {string}"
)]
fn a_linked_card_is_saved_as(
    world: &mut NotesWorld,
    text: String,
    note: String,
    path: String,
    id: String,
) {
    save_linked_cards(world, text, note, path, id);
}

#[then(expr = "the canvas {string} has {int} cards and {int} edge(s)")]
fn the_canvas_has(world: &mut NotesWorld, path: String, cards: usize, edges: usize) {
    let canvas = ReadCanvas::new(FsNoteRepository, YamlDataFormat)
        .execute(ReadCanvasRequest {
            vault_root: world.root(),
            path,
        })
        .expect("the canvas is read");
    assert_eq!((canvas.nodes.len(), canvas.edges.len()), (cards, edges));
}

#[then(expr = "the file {string} still mentions {string}")]
fn the_file_still_mentions(world: &mut NotesWorld, path: String, text: String) {
    let content = std::fs::read_to_string(std::path::Path::new(&world.root()).join(path))
        .expect("the file is read");
    assert!(content.contains(&text), "{content}");
}

fn save_linked_cards(world: &mut NotesWorld, text: String, note: String, path: String, id: String) {
    let card = |id: &str, kind: &str, x: i64| CanvasNodeRequest {
        id: id.to_string(),
        kind: kind.to_string(),
        text: None,
        file: None,
        subpath: None,
        url: None,
        label: None,
        x,
        y: 0,
        width: 250,
        height: 60,
        color: None,
    };
    SaveCanvas::new(FsNoteRepository, YamlDataFormat)
        .execute(SaveCanvasRequest {
            vault_root: world.root(),
            path,
            nodes: vec![
                CanvasNodeRequest {
                    text: Some(text),
                    ..card(&id, "text", 0)
                },
                CanvasNodeRequest {
                    file: Some(note),
                    ..card("note", "file", 400)
                },
            ],
            edges: vec![CanvasEdgeRequest {
                id: "edge".to_string(),
                from_node: id,
                from_side: Some("right".to_string()),
                to_node: "note".to_string(),
                to_side: Some("left".to_string()),
                label: None,
                color: None,
            }],
        })
        .expect("the canvas is saved");
}
