use jade_notes::domain::model::Base;
use jade_notes::domain::service::{NoteDefaults, NoteDefaultsReader};
use jade_notes::domain::value_object::Data;

fn text(value: &str) -> Data {
    Data::Text(value.to_string())
}

fn base(filters: Data, view_filters: Data) -> Base {
    let view = Data::Map(vec![
        ("type".to_string(), text("table")),
        ("filters".to_string(), view_filters),
    ]);
    Base::from_data(&Data::Map(vec![
        ("filters".to_string(), filters),
        ("views".to_string(), Data::List(vec![view])),
    ]))
    .expect("the base is valid")
}

fn and(conditions: &[&str]) -> Data {
    Data::Map(vec![(
        "and".to_string(),
        Data::List(conditions.iter().map(|condition| text(condition)).collect()),
    )])
}

#[test]
fn takes_properties_folder_and_tags_from_the_conditions_every_row_meets() {
    // Arrange
    let base = base(
        and(&[
            r#"file.inFolder("Characters/")"#,
            r##"file.hasTag("saga", "#hero")"##,
        ]),
        and(&[
            r#"tipo == "personaje" && note.edad == 30"#,
            "true == activo",
            r#"file.hasTag("saga")"#,
        ]),
    );

    // Act
    let defaults = NoteDefaultsReader.read(&base, &base.views[0]);

    // Assert
    assert_eq!(
        defaults,
        NoteDefaults {
            folder: Some("Characters".to_string()),
            properties: vec![
                (
                    "tags".to_string(),
                    Data::List(vec![text("saga"), text("hero")])
                ),
                ("tipo".to_string(), text("personaje")),
                ("edad".to_string(), Data::Number(30.0)),
                ("activo".to_string(), Data::Boolean(true)),
            ],
        }
    );
}

#[test]
fn ignores_alternatives_exclusions_and_conditions_it_cannot_satisfy() {
    // Arrange
    let any = Data::Map(vec![(
        "or".to_string(),
        Data::List(vec![text(r#"tipo == "lugar""#)]),
    )]);
    let base = base(
        any,
        and(&[
            r#"file.name == "Ana""#,
            "edad > 18",
            r#"tipo == "a" || tipo == "b""#,
            "estado == otro",
        ]),
    );

    // Act
    let defaults = NoteDefaultsReader.read(&base, &base.views[0]);

    // Assert
    assert_eq!(
        defaults,
        NoteDefaults {
            folder: None,
            properties: Vec::new(),
        }
    );
}
