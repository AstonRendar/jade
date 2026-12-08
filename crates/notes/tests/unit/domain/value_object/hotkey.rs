use jade_notes::domain::value_object::{Hotkey, InvalidHotkeyError, Modifier};

#[test]
fn parses_a_hotkey_with_sorted_unique_modifiers() {
    // Arrange
    let modifiers = ["Shift", "Mod", "Shift"];

    // Act
    let hotkey = Hotkey::parse(&modifiers, "F").expect("valid hotkey");

    // Assert
    assert_eq!(hotkey.modifiers(), &[Modifier::Mod, Modifier::Shift]);
    assert_eq!(hotkey.key(), "F");
}

#[test]
fn rejects_unknown_modifiers_and_empty_keys() {
    // Arrange
    let cases = [(vec!["Hyper"], "F"), (vec!["Mod"], " ")];

    // Act
    let results: Vec<_> = cases
        .iter()
        .map(|(modifiers, key)| Hotkey::parse(modifiers, key))
        .collect();

    // Assert
    assert_eq!(
        results,
        vec![
            Err(InvalidHotkeyError("Hyper+F".to_string())),
            Err(InvalidHotkeyError("Mod+ ".to_string()))
        ]
    );
}
