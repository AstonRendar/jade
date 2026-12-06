use cucumber::{then, when};
use jade_notes::application::add_bookmark::{AddBookmark, AddBookmarkRequest};
use jade_notes::application::list_bookmarks::{ListBookmarks, ListBookmarksRequest};
use jade_notes::application::move_bookmark::{MoveBookmark, MoveBookmarkRequest};
use jade_notes::application::remove_bookmark::{RemoveBookmark, RemoveBookmarkRequest};
use jade_notes::domain::model::Bookmark;
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(expr = "the note {string} is bookmarked at the heading {string}")]
fn a_heading_is_bookmarked(world: &mut NotesWorld, path: String, heading: String) {
    add(world, "file", path, Some(heading));
}

#[when(expr = "a bookmark group {string} is added")]
fn a_group_is_added(world: &mut NotesWorld, title: String) {
    add(world, "group", title, None);
}

#[when(expr = "the search {string} is bookmarked")]
fn a_search_is_bookmarked(world: &mut NotesWorld, query: String) {
    add(world, "search", query, None);
}

#[when(expr = "the bookmark {int} is moved into the group {int}")]
fn a_bookmark_is_moved(world: &mut NotesWorld, from: usize, group: usize) {
    MoveBookmark::new(FsNoteRepository, YamlDataFormat)
        .execute(MoveBookmarkRequest {
            vault_root: world.root(),
            from: vec![from - 1],
            to: vec![group - 1, 0],
        })
        .expect("the bookmark is moved");
}

#[when(expr = "the bookmark {int} is removed")]
fn a_bookmark_is_removed(world: &mut NotesWorld, position: usize) {
    RemoveBookmark::new(FsNoteRepository, YamlDataFormat)
        .execute(RemoveBookmarkRequest {
            vault_root: world.root(),
            position: vec![position - 1],
        })
        .expect("the bookmark is removed");
}

#[then(expr = "the bookmarks are {string}")]
fn the_bookmarks_are(world: &mut NotesWorld, expected: String) {
    let items = ListBookmarks::new(FsNoteRepository, YamlDataFormat)
        .execute(ListBookmarksRequest {
            vault_root: world.root(),
        })
        .expect("bookmarks are listed");
    assert_eq!(describe(&items), expected);
}

fn add(world: &mut NotesWorld, kind: &str, target: String, subpath: Option<String>) {
    AddBookmark::new(FsNoteRepository, YamlDataFormat)
        .execute(AddBookmarkRequest {
            vault_root: world.root(),
            group: Vec::new(),
            kind: kind.to_string(),
            target,
            subpath,
            ctime: 1_796_000_000_000.0,
        })
        .expect("the bookmark is added");
}

fn describe(items: &[Bookmark]) -> String {
    items
        .iter()
        .map(|item| {
            let target = item
                .path
                .clone()
                .or(item.query.clone())
                .or(item.title.clone())
                .unwrap_or_default();
            let subpath = item.subpath.clone().unwrap_or_default();
            let children = if item.kind == "group" {
                format!(" [{}]", describe(&item.items))
            } else {
                String::new()
            };
            format!("{} {target}{subpath}{children}", item.kind)
        })
        .collect::<Vec<_>>()
        .join(", ")
}
