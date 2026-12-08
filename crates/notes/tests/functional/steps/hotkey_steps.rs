use cucumber::gherkin::Step;
use cucumber::{then, when};
use jade_notes::application::read_hotkeys::{ReadHotkeys, ReadHotkeysRequest};
use jade_notes::application::set_hotkeys::{HotkeyRequest, SetHotkeys, SetHotkeysRequest};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use super::link_steps::table_rows;
use crate::world::NotesWorld;

#[when(expr = "the command {string} is bound to {string} {string}")]
fn the_command_is_bound(world: &mut NotesWorld, command: String, modifiers: String, key: String) {
    set(
        world,
        command,
        Some(vec![HotkeyRequest {
            modifiers: modifiers.split('+').map(str::to_string).collect(),
            key,
        }]),
    );
}

#[when(expr = "the command {string} is unbound")]
fn the_command_is_unbound(world: &mut NotesWorld, command: String) {
    set(world, command, Some(Vec::new()));
}

#[when(expr = "the command {string} is restored to its default")]
fn the_command_is_restored(world: &mut NotesWorld, command: String) {
    set(world, command, None);
}

#[then("the hotkeys are:")]
fn the_hotkeys_are(world: &mut NotesWorld, step: &Step) {
    let commands = ReadHotkeys::new(FsNoteRepository, YamlDataFormat)
        .execute(ReadHotkeysRequest {
            vault_root: world.root(),
        })
        .expect("the hotkeys are read");
    let actual: Vec<Vec<String>> = commands
        .iter()
        .map(|command| {
            let hotkeys = command
                .hotkeys
                .iter()
                .map(|hotkey| {
                    let mut parts: Vec<&str> = hotkey
                        .modifiers()
                        .iter()
                        .map(|modifier| modifier.name())
                        .collect();
                    parts.push(hotkey.key());
                    parts.join("+")
                })
                .collect::<Vec<_>>()
                .join(", ");
            vec![command.command.clone(), hotkeys]
        })
        .collect();
    assert_eq!(actual, table_rows(step));
}

fn set(world: &mut NotesWorld, command: String, hotkeys: Option<Vec<HotkeyRequest>>) {
    SetHotkeys::new(FsNoteRepository, YamlDataFormat)
        .execute(SetHotkeysRequest {
            vault_root: world.root(),
            command,
            hotkeys,
        })
        .expect("the hotkeys are set");
}
