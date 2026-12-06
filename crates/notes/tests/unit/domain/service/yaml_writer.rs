use jade_notes::domain::service::YamlWriter;
use jade_notes::domain::value_object::Data;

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

#[test]
fn writes_nested_maps_and_lists_of_maps_as_block_yaml() {
    // Arrange
    let base = map(vec![
        (
            "filters",
            map(vec![(
                "and",
                Data::List(vec![text("file.ext == \"md\""), text("!done")]),
            )]),
        ),
        (
            "views",
            Data::List(vec![map(vec![
                ("type", text("table")),
                ("name", text("Main")),
                ("order", Data::List(vec![text("file.name"), text("tipo")])),
                (
                    "sort",
                    Data::List(vec![map(vec![
                        ("property", text("file.name")),
                        ("direction", text("DESC")),
                    ])]),
                ),
                ("limit", Data::Number(10.0)),
                ("columnSize", map(vec![])),
                ("image", Data::Null),
            ])]),
        ),
    ]);

    // Act
    let yaml = YamlWriter.write(&base);

    // Assert
    assert_eq!(
        yaml,
        "filters:\n  and:\n    - file.ext == \"md\"\n    - \"!done\"\nviews:\n  - type: table\n    name: Main\n    order:\n      - file.name\n      - tipo\n    sort:\n      - property: file.name\n        direction: DESC\n    limit: 10\n    columnSize: {}\n    image:\n"
    );
}
