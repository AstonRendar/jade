use jade_notes::domain::model::Note;
use jade_notes::domain::service::MentionFinder;

use crate::support::mothers::NoteMother;

#[test]
fn finds_whole_word_mentions_ignoring_case() {
    // Arrange
    let notes = vec![
        note("Ágora.md", "# Ágora"),
        note("ideas.md", "El ágora, Ágoras y ÁGORA."),
    ];

    // Act
    let mentions = MentionFinder.find(&NoteMother::path("Ágora.md"), &notes);

    // Assert
    let texts: Vec<&str> = mentions
        .iter()
        .map(|mention| &notes[1].content()[mention.span.clone()])
        .collect();
    assert_eq!(texts, vec!["ágora", "ÁGORA"]);
}

#[test]
fn skips_mentions_inside_markdown_links_and_wikilinks() {
    // Arrange
    let notes = vec![
        note("Plan.md", ""),
        note(
            "ideas.md",
            "[el plan](https://plan.example) [[Plan|plan]] ![[Plan]] plan",
        ),
    ];

    // Act
    let mentions = MentionFinder.find(&NoteMother::path("Plan.md"), &notes);

    // Assert
    let starts: Vec<usize> = mentions.iter().map(|mention| mention.span.start).collect();
    assert_eq!(starts, vec![56]);
}

fn note(path: &str, content: &str) -> Note {
    Note::new(NoteMother::path(path), content.to_string())
}
