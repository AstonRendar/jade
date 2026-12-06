use jade_notes::application::error::NotesError;
use jade_notes::application::insert_template::{InsertTemplate, InsertTemplateRequest};
use jade_notes::application::list_templates::{ListTemplates, ListTemplatesRequest};
use jade_notes::domain::model::{EntryKind, VaultEntry};
use jade_notes::domain::port::{DataFormatError, NoteRepositoryError};
use jade_notes::domain::value_object::{Data, VaultPath};
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::VAULT;

#[test]
fn lists_the_notes_of_the_templates_folder() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_the_file_contains(&mut repository, ".obsidian/templates.json", "settings");
    given_the_vault_lists(
        &mut repository,
        &[
            "Plantillas/Día.md",
            "Plantillas/sub/Libro.md",
            "Plantillas/foto.png",
            "Otra.md",
        ],
    );

    // Act
    let templates = ListTemplates::new(repository, given_the_documents_are_understood())
        .execute(ListTemplatesRequest {
            vault_root: VAULT.to_string(),
        })
        .expect("templates");

    // Assert
    let paths: Vec<_> = templates.iter().map(|path| path.as_str()).collect();
    assert_eq!(paths, ["Plantillas/Día.md", "Plantillas/sub/Libro.md"]);
}

#[test]
fn without_a_templates_folder_there_are_no_templates() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    repository
        .expect_read_text()
        .returning(|_, path| Err(NoteRepositoryError::NotFound(path.clone())));

    // Act
    let templates =
        ListTemplates::new(repository, MockDataFormat::new()).execute(ListTemplatesRequest {
            vault_root: VAULT.to_string(),
        });

    // Assert
    assert_eq!(templates, Ok(Vec::new()));
}

#[test]
fn inserts_the_rendered_body_at_the_cursor_and_merges_the_properties() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_the_file_contains(&mut repository, ".obsidian/templates.json", "settings");
    given_the_file_contains(
        &mut repository,
        "Plantillas/Libro.md",
        "---\ntemplate\n---\nLeído el {{date}} a las {{time}}: {{title}}\n",
    );
    let content = "---\nnote\n---\nañadir: \nfin\n";

    // Act
    let inserted = InsertTemplate::new(repository, given_the_documents_are_understood())
        .execute(request(content, utf16_offset(content, "\nfin")))
        .expect("inserted");

    // Assert
    assert_eq!(
        inserted.content,
        "---\nautor: Ana\ntags:\n  - libro\n  - leído\nestado: pendiente\n---\nañadir: Leído el 06/12/2026 a las 9:05: Ana Karenina\n\nfin\n"
    );
    assert_eq!(inserted.cursor, utf16_offset(&inserted.content, "\nfin"));
}

#[test]
fn a_cursor_inside_the_properties_inserts_at_the_start_of_the_body() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_the_file_contains(&mut repository, ".obsidian/templates.json", "missing");
    given_the_file_contains(&mut repository, "Plantillas/Libro.md", "{{date}}");
    let content = "---\nnote\n---\ntexto";

    // Act
    let inserted = InsertTemplate::new(repository, given_the_documents_are_understood())
        .execute(request(content, 2))
        .expect("inserted");

    // Assert
    assert_eq!(inserted.content, "---\nnote\n---\n2026-12-06texto");
    assert_eq!(inserted.cursor, 23);
}

#[test]
fn a_malformed_note_header_is_left_alone_and_a_missing_template_is_reported() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_the_file_contains(&mut repository, ".obsidian/templates.json", "settings");
    given_the_file_contains(
        &mut repository,
        "Plantillas/Libro.md",
        "---\ntemplate\n---\nx",
    );
    let content = "---\nbroken\n---\n";
    let mut missing = MockNoteRepository::new();
    missing
        .expect_read_text()
        .returning(|_, path| Err(NoteRepositoryError::NotFound(path.clone())));

    // Act
    let inserted = InsertTemplate::new(repository, given_the_documents_are_understood())
        .execute(request(content, utf16_offset(content, "")));
    let not_found = InsertTemplate::new(missing, MockDataFormat::new()).execute(request("", 0));

    // Assert
    assert_eq!(
        inserted.map(|inserted| inserted.content),
        Ok("---\nbroken\n---\nx".to_string())
    );
    assert_eq!(
        not_found.map(|inserted| inserted.content),
        Err(NotesError::NotFound(
            VaultPath::parse("Plantillas/Libro.md").expect("path")
        ))
    );
}

fn request(content: &str, at: usize) -> InsertTemplateRequest {
    InsertTemplateRequest {
        vault_root: VAULT.to_string(),
        template: "Plantillas/Libro.md".to_string(),
        note: "Lecturas/Ana Karenina.md".to_string(),
        content: content.to_string(),
        at,
        date: "2026-12-06".to_string(),
        time: (9, 5),
    }
}

fn utf16_offset(text: &str, marker: &str) -> usize {
    let byte = if marker.is_empty() {
        text.len()
    } else {
        text.find(marker).expect("marker")
    };
    text[..byte].encode_utf16().count()
}

fn given_the_file_contains(
    repository: &mut MockNoteRepository,
    path: &'static str,
    text: &'static str,
) {
    repository
        .expect_read_text()
        .withf(move |_, candidate| candidate.as_str() == path)
        .returning(move |_, candidate| match text {
            "missing" => Err(NoteRepositoryError::NotFound(candidate.clone())),
            _ => Ok(text.to_string()),
        });
}

fn given_the_vault_lists(repository: &mut MockNoteRepository, paths: &'static [&'static str]) {
    repository.expect_list().returning(move |_| {
        Ok(paths
            .iter()
            .map(|path| VaultEntry {
                path: VaultPath::parse(path).expect("path"),
                kind: if path.ends_with(".md") {
                    EntryKind::Note
                } else {
                    EntryKind::File
                },
            })
            .collect())
    });
}

fn given_the_documents_are_understood() -> MockDataFormat {
    let text = |value: &str| Data::Text(value.to_string());
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(move |yaml| match yaml {
        "settings" => Ok(Data::Map(vec![
            ("folder".to_string(), text("Plantillas/")),
            ("dateFormat".to_string(), text("DD/MM/YYYY")),
            ("timeFormat".to_string(), text("H:mm")),
        ])),
        "template\n" => Ok(Data::Map(vec![
            (
                "tags".to_string(),
                Data::List(vec![text("libro"), text("leído")]),
            ),
            ("estado".to_string(), text("pendiente")),
        ])),
        "note\n" => Ok(Data::Map(vec![
            ("autor".to_string(), text("Ana")),
            ("tags".to_string(), Data::List(vec![text("libro")])),
        ])),
        _ => Err(DataFormatError("malformed".to_string())),
    });
    format
}
