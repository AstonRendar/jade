use cucumber::{then, when};
use jade_notes::application::read_appearance::{ReadAppearance, ReadAppearanceRequest};
use jade_notes::application::read_snippet::{ReadSnippet, ReadSnippetRequest};
use jade_notes::application::set_appearance::{SetAppearance, SetAppearanceRequest};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(expr = "the font size is set to {int} with the accent {string} and the snippet {string}")]
fn the_appearance_is_set(world: &mut NotesWorld, size: u32, accent: String, snippet: String) {
    SetAppearance::new(FsNoteRepository, YamlDataFormat)
        .execute(SetAppearanceRequest {
            vault_root: world.root(),
            font_size: size,
            accent_color: accent,
            text_font: String::new(),
            monospace_font: String::new(),
            interface_font: String::new(),
            enabled_snippets: vec![snippet],
        })
        .expect("the appearance is changed");
}

#[then(expr = "the appearance has font size {int} and the snippets {string} of {string}")]
fn the_appearance_is(world: &mut NotesWorld, size: u32, enabled: String, available: String) {
    let settings = ReadAppearance::new(FsNoteRepository, YamlDataFormat)
        .execute(ReadAppearanceRequest {
            vault_root: world.root(),
        })
        .expect("the appearance is read");
    assert_eq!(
        (
            settings.appearance.font_size(),
            settings.appearance.enabled_snippets().join(", "),
            settings.snippets.join(", ")
        ),
        (size, enabled, available)
    );
}

#[then(expr = "the snippet {string} reads {string}")]
fn the_snippet_reads(world: &mut NotesWorld, name: String, css: String) {
    let read = ReadSnippet::new(FsNoteRepository)
        .execute(ReadSnippetRequest {
            vault_root: world.root(),
            name,
        })
        .expect("the snippet is read");
    assert_eq!(read.trim(), css);
}
