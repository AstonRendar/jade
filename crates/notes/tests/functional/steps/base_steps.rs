use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use jade_notes::application::add_note_to_base::{AddNoteToBase, AddNoteToBaseRequest};
use jade_notes::application::create_base::{CreateBase, CreateBaseRequest};
use jade_notes::application::edit_base_view::{EditBaseView, EditBaseViewRequest};
use jade_notes::application::error::NotesError;
use jade_notes::application::query_base::{BaseSource, QueryBase, QueryBaseRequest};
use jade_notes::domain::model::{Cell, FilterSettings, SortSetting, ViewEdit, ViewSettings};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use super::link_steps::table_rows;
use crate::doubles::{FixedClock, NOW};
use crate::world::NotesWorld;

#[given(expr = "the file {string} contains:")]
fn the_file_contains(world: &mut NotesWorld, path: String, step: &Step) {
    let content = step
        .docstring
        .as_deref()
        .expect("the step has a text block");
    let file = std::path::PathBuf::from(format!("{}/{path}", world.root()));
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).expect("folder exists");
    }
    std::fs::write(file, content.trim_start()).expect("file is written");
}

#[when(expr = "the base {string} is queried")]
fn the_base_is_queried(world: &mut NotesWorld, path: String) {
    query(world, path, None);
}

#[when(expr = "the view {string} of the base {string} is queried")]
fn the_view_is_queried(world: &mut NotesWorld, view: String, path: String) {
    query(world, path, Some(view));
}

#[when(expr = "the base {string} embedded in {string} is queried")]
fn the_embedded_base_is_queried(world: &mut NotesWorld, path: String, note: String) {
    run(world, BaseSource::File(path), note, None);
}

#[when(expr = "this base in a code block of {string} is queried:")]
fn the_code_block_is_queried(world: &mut NotesWorld, note: String, step: &Step) {
    let code = step
        .docstring
        .as_deref()
        .expect("the step has a text block");
    run(
        world,
        BaseSource::Block(code.trim_start().to_string()),
        note,
        None,
    );
}

#[then(expr = "the base table has the columns {string}")]
fn the_columns_are(world: &mut NotesWorld, columns: String) {
    let table = &world.base.as_ref().expect("the base was queried").table;
    let actual: Vec<&str> = table
        .columns
        .iter()
        .map(|column| column.display_name.as_deref().unwrap_or(&column.key))
        .collect();
    assert_eq!(actual.join(", "), columns);
}

#[then("the base rows are:")]
fn the_rows_are(world: &mut NotesWorld, step: &Step) {
    let table = &world.base.as_ref().expect("the base was queried").table;
    let actual: Vec<Vec<String>> = table
        .rows
        .iter()
        .map(|row| {
            let cells: Vec<String> = row.cells.iter().map(text).collect();
            vec![
                row.path.as_str().to_string(),
                cells.join(" | ").trim_end().to_string(),
            ]
        })
        .collect();
    let expected: Vec<Vec<String>> = table_rows(step)
        .into_iter()
        .map(|row| vec![row[0].clone(), row[1].trim_end().to_string()])
        .collect();
    assert_eq!(actual, expected);
}

#[then(expr = "the base summaries are {string}")]
fn the_summaries_are(world: &mut NotesWorld, expected: String) {
    let table = &world.base.as_ref().expect("the base was queried").table;
    let actual: Vec<String> = table
        .summaries
        .iter()
        .flatten()
        .map(|(name, cell)| format!("{name}: {}", text(cell)))
        .collect();
    assert_eq!(actual.join(", "), expected);
}

#[then("the operation fails because the base is invalid")]
fn fails_because_the_base_is_invalid(world: &mut NotesWorld) {
    assert!(matches!(world.last_error, Some(NotesError::InvalidBase(_))));
}

fn query(world: &mut NotesWorld, path: String, view: Option<String>) {
    run(world, BaseSource::File(path.clone()), path, view);
}

fn run(world: &mut NotesWorld, source: BaseSource, this: String, view: Option<String>) {
    let result = QueryBase::new(FsNoteRepository, YamlDataFormat, FixedClock(NOW)).execute(
        QueryBaseRequest {
            vault_root: world.root(),
            source,
            this,
            view,
        },
    );
    world.base = world.record(result);
}

fn text(cell: &Cell) -> String {
    match cell {
        Cell::Null => String::new(),
        Cell::Text(text) => text.clone(),
        Cell::List(items) => items.iter().map(text).collect::<Vec<_>>().join(", "),
        Cell::Link { target, .. } => target.clone(),
        Cell::Number(number) => number.to_string(),
        other => format!("{other:?}"),
    }
}

#[when(expr = "a base named {string} is created in {string}")]
fn a_base_is_created(world: &mut NotesWorld, name: String, folder: String) {
    CreateBase::new(FsNoteRepository)
        .execute(CreateBaseRequest {
            vault_root: world.root(),
            folder: Some(folder),
            name,
        })
        .expect("the base is created");
}

#[when(expr = "the view {int} of the base {string} is configured as:")]
fn the_view_is_configured(world: &mut NotesWorld, view: usize, path: String, step: &Step) {
    let rows = table_rows_with_header(step);
    let field = |name: &str| {
        rows.iter()
            .find(|row| row[0] == name)
            .map(|row| row[1].clone())
            .unwrap_or_default()
    };
    let list = |text: String| -> Vec<String> {
        text.split(", ")
            .filter(|item| !item.is_empty())
            .map(str::to_string)
            .collect()
    };
    let sort = list(field("sort"))
        .into_iter()
        .map(|key| {
            let (property, direction) = key.rsplit_once(' ').expect("a direction");
            SortSetting {
                property: property.to_string(),
                descending: direction == "DESC",
            }
        })
        .collect();
    let settings = ViewSettings {
        kind: field("type"),
        name: field("name"),
        order: list(field("order")),
        sort,
        filters: FilterSettings::All(list(field("filters"))),
        group_by: None,
        limit: None,
    };
    edit(world, path, view - 1, ViewEdit::Configure(settings));
}

#[when(expr = "the view {int} of the base {string} is duplicated")]
fn the_view_is_duplicated(world: &mut NotesWorld, view: usize, path: String) {
    edit(
        world,
        path,
        view - 1,
        ViewEdit::Duplicate("Copy".to_string()),
    );
}

#[when(expr = "the view {int} of the base {string} is deleted")]
fn the_view_is_deleted(world: &mut NotesWorld, view: usize, path: String) {
    edit(world, path, view - 1, ViewEdit::Delete);
}

#[then(expr = "the base {string} has {int} view(s)")]
fn the_base_has_views(world: &mut NotesWorld, path: String, count: usize) {
    query(world, path, None);
    let views = &world.base.as_ref().expect("the base was queried").views;
    assert_eq!(views.len(), count);
}

#[when(expr = "the note {string} is added from the view {string} of the base {string}")]
fn the_note_is_added(world: &mut NotesWorld, title: String, view: String, base: String) {
    AddNoteToBase::new(FsNoteRepository, YamlDataFormat)
        .execute(AddNoteToBaseRequest {
            vault_root: world.root(),
            base,
            view: Some(view),
            title,
        })
        .expect("the note is added");
}

#[then(expr = "the view {string} of the base {string} shows {string}")]
fn the_view_shows(world: &mut NotesWorld, view: String, base: String, path: String) {
    query(world, base, Some(view));
    let rows = &world
        .base
        .as_ref()
        .expect("the base was queried")
        .table
        .rows;
    assert!(rows.iter().any(|row| row.path.as_str() == path));
}

fn edit(world: &mut NotesWorld, path: String, view: usize, edit: ViewEdit) {
    EditBaseView::new(FsNoteRepository, YamlDataFormat)
        .execute(EditBaseViewRequest {
            vault_root: world.root(),
            path,
            view,
            edit,
        })
        .expect("the view is edited");
}

fn table_rows_with_header(step: &Step) -> Vec<Vec<String>> {
    step.table
        .as_ref()
        .expect("the step has a table")
        .rows
        .clone()
}
