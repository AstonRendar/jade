use cucumber::gherkin::Step;
use cucumber::{then, when};
use jade_notes::application::build_graph::{BuildGraph, BuildGraphRequest};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use super::link_steps::table_rows;
use crate::world::NotesWorld;

#[when("the graph is built")]
fn the_graph_is_built(world: &mut NotesWorld) {
    world.graph = Some(
        BuildGraph::new(FsNoteRepository, YamlDataFormat)
            .execute(BuildGraphRequest {
                vault_root: world.root(),
            })
            .expect("the graph is built"),
    );
}

#[then("the graph nodes are:")]
fn the_graph_nodes_are(world: &mut NotesWorld, step: &Step) {
    let graph = world.graph.as_ref().expect("a graph was built");
    let actual: Vec<Vec<String>> = graph
        .nodes
        .iter()
        .map(|node| {
            vec![
                node.id.clone(),
                if node.resolved { "yes" } else { "no" }.to_string(),
            ]
        })
        .collect();
    assert_eq!(actual, table_rows(step));
}

#[then("the graph links are:")]
fn the_graph_links_are(world: &mut NotesWorld, step: &Step) {
    let graph = world.graph.as_ref().expect("a graph was built");
    let actual: Vec<Vec<String>> = graph
        .links
        .iter()
        .map(|link| {
            vec![
                graph.nodes[link.source].id.clone(),
                graph.nodes[link.target].id.clone(),
            ]
        })
        .collect();
    assert_eq!(actual, table_rows(step));
}
