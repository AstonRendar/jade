use cucumber::{then, when};
use jade_notes::application::read_pinned_commands::{
    ReadPinnedCommands, ReadPinnedCommandsRequest,
};
use jade_notes::application::set_pinned_commands::{SetPinnedCommands, SetPinnedCommandsRequest};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(expr = "the commands {string} are pinned")]
fn the_commands_are_pinned(world: &mut NotesWorld, ids: String) {
    SetPinnedCommands::new(FsNoteRepository, YamlDataFormat)
        .execute(SetPinnedCommandsRequest {
            vault_root: world.root(),
            ids: ids.split(", ").map(str::to_string).collect(),
        })
        .expect("the commands are pinned");
}

#[then(expr = "the pinned commands are {string}")]
fn the_pinned_commands_are(world: &mut NotesWorld, expected: String) {
    let pinned = ReadPinnedCommands::new(FsNoteRepository, YamlDataFormat)
        .execute(ReadPinnedCommandsRequest {
            vault_root: world.root(),
        })
        .expect("the pinned commands are read");
    assert_eq!(pinned.join(", "), expected);
}
