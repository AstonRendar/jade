use jade_notes::domain::value_object::ExcludedFiles;

#[test]
fn excludes_paths_by_prefix_or_regular_expression_like_obsidian() {
    // Arrange
    let excluded = ExcludedFiles::new(&[
        "Archive/".to_string(),
        "/\\.pdf$/".to_string(),
        "/[invalid/".to_string(),
    ]);
    let paths = [
        "Archive/Old.md",
        "Archive",
        "Notes/Archive/Old.md",
        "Papers/Paper.pdf",
        "Notes/Plan.md",
    ];

    // Act
    let results: Vec<bool> = paths.iter().map(|path| excluded.excludes(path)).collect();

    // Assert
    assert_eq!(results, vec![true, false, false, true, false]);
}

#[test]
fn excludes_nothing_without_filters() {
    // Arrange
    let excluded = ExcludedFiles::new(&[]);

    // Act
    let result = excluded.excludes("Archive/Old.md");

    // Assert
    assert!(!result);
}
