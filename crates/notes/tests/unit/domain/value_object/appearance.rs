use jade_notes::domain::value_object::{Appearance, Data, InvalidAppearanceError};

#[test]
fn reads_obsidian_appearance_settings_falling_back_to_the_defaults() {
    // Arrange
    let custom = map(vec![
        ("baseFontSize", Data::Number(18.0)),
        ("accentColor", text("#7F6DF2")),
        ("textFontFamily", text(" Georgia ")),
        ("monospaceFontFamily", text("Fira Code")),
        ("interfaceFontFamily", text("")),
        (
            "enabledCssSnippets",
            Data::List(vec![text("wide"), text("../escape"), Data::Number(1.0)]),
        ),
        ("theme", text("obsidian")),
    ]);
    let odd = map(vec![
        ("baseFontSize", Data::Number(99.0)),
        ("accentColor", text("purple")),
    ]);

    // Act
    let read = [
        Appearance::from_settings(&custom),
        Appearance::from_settings(&odd),
        Appearance::from_settings(&Data::Null),
    ];

    // Assert
    assert_eq!(
        read[0],
        Appearance::new(
            18,
            "#7f6df2",
            ["Georgia", "Fira Code", ""],
            vec!["wide".to_string()]
        )
        .expect("valid")
    );
    let defaults = Appearance::new(16, "", ["", "", ""], vec![]).expect("valid");
    assert_eq!(read[1], defaults);
    assert_eq!(read[2], defaults);
    assert_eq!(defaults.accent_color(), None);
}

#[test]
fn rejects_sizes_colours_and_snippet_names_obsidian_would_not_use() {
    // Arrange
    let attempts = [
        Appearance::new(9, "", ["", "", ""], vec![]),
        Appearance::new(16, "#12345", ["", "", ""], vec![]),
        Appearance::new(16, "", ["", "", ""], vec!["a/b".to_string()]),
        Appearance::new(16, "", ["", "", ""], vec![".hidden".to_string()]),
    ];

    // Act
    let errors: Vec<_> = attempts.into_iter().map(Result::err).collect();

    // Assert
    assert_eq!(
        errors,
        vec![
            Some(InvalidAppearanceError::FontSize(9)),
            Some(InvalidAppearanceError::AccentColor("#12345".to_string())),
            Some(InvalidAppearanceError::SnippetName("a/b".to_string())),
            Some(InvalidAppearanceError::SnippetName(".hidden".to_string())),
        ]
    );
}

#[test]
fn writes_the_keys_obsidian_reads() {
    // Arrange
    let appearance =
        Appearance::new(20, "#ABC", ["Serif", "", ""], vec!["wide".to_string()]).expect("valid");

    // Act
    let settings = appearance.to_settings();

    // Assert
    assert_eq!(
        settings,
        vec![
            ("baseFontSize", Data::Number(20.0)),
            ("accentColor", text("#abc")),
            ("textFontFamily", text("Serif")),
            ("monospaceFontFamily", text("")),
            ("interfaceFontFamily", text("")),
            ("enabledCssSnippets", Data::List(vec![text("wide")])),
        ]
    );
}

fn text(value: &str) -> Data {
    Data::Text(value.to_string())
}

fn map(entries: Vec<(&str, Data)>) -> Data {
    Data::Map(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}
