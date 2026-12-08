use jade_notes::domain::service::{LinkRewriter, NoteMove};

use crate::support::mothers::NoteMother;

#[test]
fn points_links_to_the_new_name() {
    // Arrange
    let moves = [note_move("plan.md", "Roadmap.md")];

    // Act
    let rewritten = rewrite("See [[Plan]] today.", &moves, &["plan.md", "ideas.md"]);

    // Assert
    assert_eq!(rewritten.as_deref(), Some("See [[Roadmap]] today."));
}

#[test]
fn keeps_headings_aliases_and_embeds() {
    // Arrange
    let moves = [note_move("plan.md", "Roadmap.md")];

    // Act
    let rewritten = rewrite("![[Plan#Goals|our goals]]", &moves, &["plan.md"]);

    // Assert
    assert_eq!(rewritten.as_deref(), Some("![[Roadmap#Goals|our goals]]"));
}

#[test]
fn keeps_path_style_links_as_paths() {
    // Arrange
    let moves = [note_move("projects/plan.md", "archive/plan.md")];

    // Act
    let rewritten = rewrite("[[projects/plan]]", &moves, &["projects/plan.md"]);

    // Assert
    assert_eq!(rewritten.as_deref(), Some("[[archive/plan]]"));
}

#[test]
fn leaves_links_that_still_resolve_to_the_moved_note() {
    // Arrange
    let moves = [note_move("plan.md", "work/plan.md")];

    // Act
    let rewritten = rewrite("[[plan]]", &moves, &["plan.md", "other/deep/plan.md"]);

    // Assert
    assert_eq!(rewritten, None);
}

#[test]
fn uses_the_path_when_the_new_name_would_be_ambiguous() {
    // Arrange
    let moves = [note_move("plan.md", "a/b/plan.md")];

    // Act
    let rewritten = rewrite("[[plan]]", &moves, &["plan.md", "x/plan.md"]);

    // Assert
    assert_eq!(rewritten.as_deref(), Some("[[a/b/plan]]"));
}

#[test]
fn leaves_other_links_and_code_untouched() {
    // Arrange
    let moves = [note_move("plan.md", "Roadmap.md")];
    let content = "[[Ideas]] `[[Plan]]`\n```\n[[Plan]]\n```\n[[Plan]]";

    // Act
    let rewritten = rewrite(content, &moves, &["plan.md", "ideas.md"]);

    // Assert
    assert_eq!(
        rewritten.as_deref(),
        Some("[[Ideas]] `[[Plan]]`\n```\n[[Plan]]\n```\n[[Roadmap]]")
    );
}

#[test]
fn rewrites_several_links_on_a_line_with_multibyte_text() {
    // Arrange
    let moves = [note_move("plan.md", "Planificación.md")];

    // Act
    let rewritten = rewrite("ñ [[Plan]] y [[plan|el plan]]", &moves, &["plan.md"]);

    // Assert
    assert_eq!(
        rewritten.as_deref(),
        Some("ñ [[Planificación]] y [[Planificación|el plan]]")
    );
}

#[test]
fn rewrites_markdown_links_percent_encoded_with_their_extension() {
    // Arrange
    let moves = [note_move("Plan.md", "Archive/My Plan.md")];

    // Act
    let rewritten = rewrite(
        "[the plan](Plan.md#Goals) and [same](Plan)",
        &moves,
        &["Plan.md", "My Plan.md"],
    );

    // Assert
    assert_eq!(
        rewritten.as_deref(),
        Some("[the plan](Archive/My%20Plan.md#Goals) and [same](Archive/My%20Plan)")
    );
}

#[test]
fn keeps_relative_links_relative_to_their_note() {
    // Arrange
    let moves = [note_move("Lore/Plan.md", "Lore/old/Plan.md")];

    // Act
    let rewritten = rewrite_in(
        "Lore/sub/Torre.md",
        "[p](../Plan.md) [[../Plan]]",
        &moves,
        &["Lore/Plan.md", "Lore/sub/Torre.md"],
    );

    // Assert
    assert_eq!(
        rewritten.as_deref(),
        Some("[p](../old/Plan.md) [[../old/Plan]]")
    );
}

#[test]
fn updates_the_relative_links_of_a_moved_note() {
    // Arrange
    let moves = [note_move("Lore/Torre.md", "Lore/sub/Torre.md")];

    // Act
    let rewritten = rewrite_in(
        "Lore/Torre.md",
        "[p](../Plan.md) [[Plan]]",
        &moves,
        &["Plan.md", "Lore/Torre.md"],
    );

    // Assert
    assert_eq!(rewritten.as_deref(), Some("[p](../../Plan.md) [[Plan]]"));
}

fn note_move(from: &str, to: &str) -> NoteMove {
    NoteMove {
        from: NoteMother::path(from),
        to: NoteMother::path(to),
    }
}

fn rewrite(content: &str, moves: &[NoteMove], before: &[&str]) -> Option<String> {
    rewrite_in("inbox.md", content, moves, before)
}

fn rewrite_in(source: &str, content: &str, moves: &[NoteMove], before: &[&str]) -> Option<String> {
    LinkRewriter.rewrite(
        &NoteMother::path(source),
        content,
        moves,
        &NoteMother::paths(before),
    )
}
