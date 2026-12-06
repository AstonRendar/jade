use jade_notes::domain::model::{
    BaseDocument, FilterSettings, SortSetting, ViewEdit, ViewSettings,
};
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

fn document() -> BaseDocument {
    BaseDocument::from_data(map(vec![
        ("filters", text("file.ext == \"md\"")),
        (
            "views",
            Data::List(vec![
                map(vec![
                    ("type", text("table")),
                    ("name", text("Characters")),
                    (
                        "filters",
                        map(vec![("and", Data::List(vec![text("tipo == \"a\"")]))]),
                    ),
                    ("order", Data::List(vec![text("file.name"), text("tipo")])),
                    (
                        "sort",
                        Data::List(vec![map(vec![
                            ("property", text("tipo")),
                            ("direction", text("DESC")),
                        ])]),
                    ),
                    ("columnSize", map(vec![("tipo", Data::Number(120.0))])),
                ]),
                map(vec![
                    ("type", text("cards")),
                    ("name", text("Nested")),
                    (
                        "filters",
                        map(vec![(
                            "or",
                            Data::List(vec![map(vec![("not", Data::List(vec![text("x")]))])]),
                        )]),
                    ),
                    (
                        "groupBy",
                        map(vec![("property", text("tipo")), ("direction", text("ASC"))]),
                    ),
                    ("limit", Data::Number(5.0)),
                ]),
            ]),
        ),
    ]))
    .expect("a base document")
}

fn settings(kind: &str, name: &str) -> ViewSettings {
    ViewSettings {
        kind: kind.to_string(),
        name: name.to_string(),
        order: vec!["file.name".to_string()],
        sort: Vec::new(),
        filters: FilterSettings::None,
        group_by: None,
        limit: None,
    }
}

#[test]
fn reads_the_settings_of_each_view() {
    // Arrange
    let document = document();

    // Act
    let first = document.settings(0);
    let second = document.settings(1);

    // Assert
    assert_eq!(
        first,
        Some(ViewSettings {
            kind: "table".to_string(),
            name: "Characters".to_string(),
            order: vec!["file.name".to_string(), "tipo".to_string()],
            sort: vec![SortSetting {
                property: "tipo".to_string(),
                descending: true
            }],
            filters: FilterSettings::All(vec!["tipo == \"a\"".to_string()]),
            group_by: None,
            limit: None,
        })
    );
    let second = second.expect("a second view");
    assert_eq!(second.filters, FilterSettings::Complex);
    assert_eq!(
        second.group_by,
        Some(SortSetting {
            property: "tipo".to_string(),
            descending: false
        })
    );
    assert_eq!(second.limit, Some(5));
    assert_eq!(document.settings(2), None);
}

#[test]
fn configures_a_view_keeping_its_other_keys_and_complex_filters() {
    // Arrange
    let mut document = document();
    let mut changed = settings("list", "People");
    changed.order = vec!["tipo".to_string()];
    changed.sort = vec![SortSetting {
        property: "file.name".to_string(),
        descending: false,
    }];
    changed.filters = FilterSettings::Any(vec!["a".to_string(), "b".to_string()]);
    let mut nested = settings("cards", "Nested");
    nested.filters = FilterSettings::Complex;

    // Act
    let first = document.edit(0, ViewEdit::Configure(changed.clone()));
    let second = document.edit(1, ViewEdit::Configure(nested));

    // Assert
    assert_eq!((first, second), (Ok(0), Ok(1)));
    assert_eq!(document.settings(0), Some(changed));
    let views = document.to_data();
    let views = views.get("views").and_then(Data::as_list).expect("views");
    assert_eq!(
        views[0].get("columnSize"),
        Some(&map(vec![("tipo", Data::Number(120.0))]))
    );
    assert_eq!(
        document.settings(1).map(|view| view.filters),
        Some(FilterSettings::Complex)
    );
    assert_eq!(views[1].get("groupBy"), None);
    assert_eq!(views[1].get("limit"), None);
    assert!(views[1].get("filters").is_some());
}

#[test]
fn adds_duplicates_and_deletes_views() {
    // Arrange
    let mut document = document();

    // Act
    let added = document.edit(0, ViewEdit::Add(settings("table", "New")));
    let duplicated = document.edit(0, ViewEdit::Duplicate("Copy".to_string()));
    let copy = document.settings(1).map(|view| (view.name, view.order));
    let deleted = document.edit(1, ViewEdit::Delete);

    // Assert
    assert_eq!((added, duplicated, deleted), (Ok(2), Ok(1), Ok(0)));
    assert_eq!(
        copy,
        Some((
            "Copy".to_string(),
            vec!["file.name".to_string(), "tipo".to_string()]
        ))
    );
    let names: Vec<String> = (0..4)
        .filter_map(|index| document.settings(index))
        .map(|view| view.name)
        .collect();
    assert_eq!(names, vec!["Characters", "Nested", "New"]);
    assert_eq!(
        document
            .to_data()
            .get("views")
            .and_then(Data::as_list)
            .map(<[Data]>::len),
        Some(3)
    );
}

#[test]
fn keeps_at_least_one_view_and_refuses_unknown_views() {
    // Arrange
    let mut single = BaseDocument::from_data(Data::Null).expect("an empty base");

    // Act
    let last = single.edit(0, ViewEdit::Delete);
    let unknown = single.edit(3, ViewEdit::Duplicate("Copy".to_string()));

    // Assert
    assert!(last.is_err());
    assert!(unknown.is_err());
    assert_eq!(
        single.settings(0).map(|view| view.order),
        Some(vec!["file.name".to_string()])
    );
}

#[test]
fn refuses_documents_that_are_not_maps() {
    // Arrange
    let list = Data::List(Vec::new());

    // Act
    let document = BaseDocument::from_data(list);

    // Assert
    assert!(document.is_err());
}
