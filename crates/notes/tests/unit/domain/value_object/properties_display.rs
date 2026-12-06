use jade_notes::domain::value_object::PropertiesDisplay;

#[test]
fn reads_obsidian_setting_names() {
    // Arrange
    let names = ["visible", "hidden", "source", "unknown"];

    // Act
    let displays: Vec<_> = names
        .iter()
        .map(|name| PropertiesDisplay::from_name(name))
        .collect();

    // Assert
    assert_eq!(
        displays,
        vec![
            Some(PropertiesDisplay::Visible),
            Some(PropertiesDisplay::Hidden),
            Some(PropertiesDisplay::Source),
            None
        ]
    );
}

#[test]
fn shows_properties_when_the_setting_is_missing_or_unknown() {
    // Arrange
    let settings = [None, Some("sideways"), Some("source")];

    // Act
    let displays: Vec<_> = settings
        .into_iter()
        .map(PropertiesDisplay::from_setting)
        .collect();

    // Assert
    assert_eq!(
        displays,
        vec![
            PropertiesDisplay::Visible,
            PropertiesDisplay::Visible,
            PropertiesDisplay::Source
        ]
    );
    assert_eq!(PropertiesDisplay::Hidden.name(), "hidden");
}
