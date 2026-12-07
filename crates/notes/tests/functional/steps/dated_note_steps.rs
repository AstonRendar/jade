use cucumber::{then, when};
use jade_notes::application::open_dated_note::{
    OpenDatedNote, OpenDatedNoteRequest, DAILY_NOTE, UNIQUE_NOTE,
};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(expr = "the daily note of {string} at {int}:{int} is opened")]
fn the_daily_note_is_opened(world: &mut NotesWorld, date: String, hour: u32, minute: u32) {
    let result = OpenDatedNote::new(FsNoteRepository, YamlDataFormat, DAILY_NOTE).execute(
        OpenDatedNoteRequest {
            vault_root: world.root(),
            date,
            time: (hour, minute),
        },
    );
    world.daily = world.record(result);
}

#[then(expr = "the daily note is {string} and it was created")]
fn the_daily_note_was_created(world: &mut NotesWorld, path: String) {
    let daily = world.daily.as_ref().expect("a daily note was opened");
    assert_eq!((daily.path.as_str(), daily.created), (path.as_str(), true));
}

#[then(expr = "the daily note is {string} and it already existed")]
fn the_daily_note_existed(world: &mut NotesWorld, path: String) {
    let daily = world.daily.as_ref().expect("a daily note was opened");
    assert_eq!((daily.path.as_str(), daily.created), (path.as_str(), false));
}

#[when(expr = "the unique note of {string} at {int}:{int} is created")]
fn the_unique_note_is_created(world: &mut NotesWorld, date: String, hour: u32, minute: u32) {
    let result = OpenDatedNote::new(FsNoteRepository, YamlDataFormat, UNIQUE_NOTE).execute(
        OpenDatedNoteRequest {
            vault_root: world.root(),
            date,
            time: (hour, minute),
        },
    );
    world.daily = world.record(result);
}

#[then(expr = "the unique note is {string} and it was created")]
fn the_unique_note_was_created(world: &mut NotesWorld, path: String) {
    the_daily_note_was_created(world, path);
}
