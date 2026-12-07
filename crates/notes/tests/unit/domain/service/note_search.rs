use jade_notes::domain::model::Note;
use jade_notes::domain::service::{NoteSearch, SearchHit, SearchableNote};
use jade_notes::domain::value_object::{Data, SearchQuery};

use crate::support::mothers::NoteMother;

#[test]
fn finds_matching_lines_in_every_note() {
    // Arrange
    let notes = vec![
        note("a.md", "Jade notes\nnothing"),
        note("b.md", "other\n  more about JADE  "),
    ];

    // Act
    let hits = NoteSearch::default().search(&query("jade"), &notes);

    // Assert
    assert_eq!(
        hits,
        vec![
            hit("a.md", 1, "Jade notes"),
            hit("b.md", 2, "more about JADE")
        ]
    );
}

#[test]
fn matches_note_titles_even_without_content_hits() {
    // Arrange
    let notes = vec![note("projects/Jade roadmap.md", "nothing here")];

    // Act
    let hits = NoteSearch::default().search(&query("roadmap"), &notes);

    // Assert
    assert_eq!(
        hits,
        vec![hit("projects/Jade roadmap.md", 0, "Jade roadmap")]
    );
}

#[test]
fn stops_at_the_result_limit() {
    // Arrange
    let notes = vec![note("a.md", "jade\njade\njade")];

    // Act
    let hits = NoteSearch::with_limit(2).search(&query("jade"), &notes);

    // Assert
    assert_eq!(hits.len(), 2);
}

#[test]
fn combines_terms_with_and_or_negation_and_groups() {
    // Arrange
    let notes = vec![
        note("a.md", "jade notes"),
        note("b.md", "jade draft"),
        note("c.md", "obsidian notes"),
    ];

    // Act
    let found = [
        "jade -draft",
        "jade OR obsidian",
        "(draft OR obsidian) -notes",
        "\"jade notes\"",
        "/^obs.*s$/",
    ]
    .map(|raw| paths(&NoteSearch::default().search(&query(raw), &notes)));

    // Assert
    assert_eq!(
        found,
        [
            vec!["a.md"],
            vec!["a.md", "b.md", "c.md"],
            vec!["b.md"],
            vec!["a.md"],
            vec!["c.md"],
        ]
    );
}

#[test]
fn filters_by_file_path_tags_and_properties() {
    // Arrange
    let mut tagged = note("viajes/Roma.md", "---\nestado: hecho\n---\nCiudad");
    tagged.tags = vec!["Lugar/Italia".to_string()];
    tagged.properties = vec![("estado".to_string(), Data::Text("hecho".to_string()))];
    let notes = vec![tagged, note("Roma antigua.md", "#lugar sin más")];

    // Act
    let found = [
        "file:roma",
        "path:viajes",
        "tag:#lugar",
        "#lugar/italia",
        "[estado]",
        "[estado:hecho]",
        "[estado:pendiente]",
    ]
    .map(|raw| paths(&NoteSearch::default().search(&query(raw), &notes)));

    // Assert
    assert_eq!(
        found,
        [
            vec!["viajes/Roma.md", "Roma antigua.md"],
            vec!["viajes/Roma.md"],
            vec!["viajes/Roma.md"],
            vec!["viajes/Roma.md"],
            vec!["viajes/Roma.md"],
            vec!["viajes/Roma.md"],
            vec![],
        ]
    );
}

#[test]
fn looks_for_terms_together_in_a_line_a_section_or_a_task() {
    // Arrange
    let notes = vec![
        note("a.md", "# Uno\nroma\n# Dos\nparís\n- [ ] comprar pan"),
        note("b.md", "# Uno\nroma parís\n- [x] comprar pan"),
    ];

    // Act
    let found = [
        "line:(roma parís)",
        "section:(roma parís)",
        "roma parís",
        "task-todo:pan",
        "task-done:pan",
        "task:",
    ]
    .map(|raw| paths(&NoteSearch::default().search(&query(raw), &notes)));

    // Assert
    assert_eq!(
        found,
        [
            vec!["b.md"],
            vec!["b.md"],
            vec!["a.md", "b.md"],
            vec!["a.md"],
            vec!["b.md"],
            vec!["a.md", "b.md"],
        ]
    );
}

#[test]
fn looks_for_terms_together_in_a_block_and_matches_case_when_asked() {
    // Arrange
    let notes = vec![
        note(
            "a.md",
            "Roma es
bonita

París también",
        ),
        note(
            "b.md",
            "Roma

parís

- HappyCat",
        ),
        note("c.md", "happycat roma"),
    ];

    // Act
    let found = [
        "block:(roma parís)",
        "block:(roma bonita)",
        "match-case:HappyCat",
        "ignore-case:HAPPYCAT",
        "match-case:/Happy\\w+/",
    ]
    .map(|raw| paths(&NoteSearch::default().search(&query(raw), &notes)));

    // Assert
    assert_eq!(
        found,
        [
            Vec::<String>::new(),
            vec!["a.md".to_string()],
            vec!["b.md".to_string()],
            vec!["b.md".to_string(), "c.md".to_string()],
            vec!["b.md".to_string()],
        ]
    );
}

fn paths(hits: &[SearchHit]) -> Vec<String> {
    let mut paths: Vec<String> = hits
        .iter()
        .map(|hit| hit.path.as_str().to_string())
        .collect();
    paths.dedup();
    paths
}

fn note(path: &str, content: &str) -> SearchableNote {
    SearchableNote {
        note: Note::new(NoteMother::path(path), content.to_string()),
        tags: Vec::new(),
        properties: Vec::new(),
    }
}

fn query(raw: &str) -> SearchQuery {
    SearchQuery::parse(raw).expect("valid query")
}

fn hit(path: &str, line: usize, text: &str) -> SearchHit {
    SearchHit {
        path: NoteMother::path(path),
        line,
        text: text.to_string(),
    }
}
