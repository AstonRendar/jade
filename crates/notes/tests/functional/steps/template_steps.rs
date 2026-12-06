use cucumber::{then, when};
use jade_notes::application::insert_template::{InsertTemplate, InsertTemplateRequest};
use jade_notes::application::list_templates::{ListTemplates, ListTemplatesRequest};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[then(expr = "the templates are {string}")]
fn the_templates_are(world: &mut NotesWorld, expected: String) {
    let templates = ListTemplates::new(FsNoteRepository, YamlDataFormat)
        .execute(ListTemplatesRequest {
            vault_root: world.root(),
        })
        .expect("templates are listed");
    let paths: Vec<_> = templates.iter().map(|path| path.as_str()).collect();
    assert_eq!(paths.join(", "), expected);
}

#[when(expr = "the template {string} is inserted at the end of {string} on {string}")]
fn a_template_is_inserted(world: &mut NotesWorld, template: String, note: String, date: String) {
    let content = std::fs::read_to_string(std::path::Path::new(&world.root()).join(&note))
        .expect("the note is read");
    let inserted = InsertTemplate::new(FsNoteRepository, YamlDataFormat)
        .execute(InsertTemplateRequest {
            vault_root: world.root(),
            template,
            note,
            at: content.encode_utf16().count(),
            content,
            date,
            time: (9, 0),
        })
        .expect("the template is inserted");
    world.written = inserted.content;
}

#[then("the note with the template reads:")]
fn the_note_reads(world: &mut NotesWorld, step: &cucumber::gherkin::Step) {
    let expected = step.docstring.clone().unwrap_or_default();
    assert_eq!(world.written, format!("{}\n", expected.trim()));
}
