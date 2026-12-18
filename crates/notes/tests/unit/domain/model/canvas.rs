use jade_notes::domain::model::{
    Canvas, CanvasEdge, CanvasNode, CanvasNodeKind, InvalidCanvasError,
};
use jade_notes::domain::value_object::Data;

#[test]
fn reads_every_kind_of_node_and_the_edges() {
    // Arrange
    let data = document(
        vec![
            node("a", "text", vec![("text", text("# Idea"))]),
            node(
                "b",
                "file",
                vec![("file", text("Notes/Plan.md")), ("subpath", text("#Goals"))],
            ),
            node("c", "link", vec![("url", text("https://example.com"))]),
            node(
                "d",
                "group",
                vec![("label", text("Ideas")), ("color", text("4"))],
            ),
        ],
        vec![edge(
            "e",
            "a",
            "b",
            vec![("fromSide", text("right")), ("label", text("leads to"))],
        )],
    );

    // Act
    let canvas = Canvas::from_data(data).expect("valid canvas");

    // Assert
    assert_eq!(
        canvas
            .nodes()
            .iter()
            .map(|node| node.kind.clone())
            .collect::<Vec<_>>(),
        vec![
            CanvasNodeKind::Text {
                text: "# Idea".to_string()
            },
            CanvasNodeKind::File {
                file: "Notes/Plan.md".to_string(),
                subpath: Some("#Goals".to_string())
            },
            CanvasNodeKind::Link {
                url: "https://example.com".to_string()
            },
            CanvasNodeKind::Group {
                label: Some("Ideas".to_string())
            },
        ]
    );
    assert_eq!(canvas.nodes()[3].color, Some("4".to_string()));
    assert_eq!(
        canvas.edges(),
        vec![CanvasEdge {
            id: "e".to_string(),
            from_node: "a".to_string(),
            from_side: Some("right".to_string()),
            to_node: "b".to_string(),
            to_side: None,
            label: Some("leads to".to_string()),
            color: None,
        }]
    );
}

#[test]
fn an_empty_file_is_an_empty_canvas() {
    // Act
    let canvas = Canvas::from_data(Data::Null).expect("valid canvas");

    // Assert
    assert_eq!(
        canvas.to_data(),
        Data::Map(vec![
            ("nodes".to_string(), Data::List(vec![])),
            ("edges".to_string(), Data::List(vec![])),
        ])
    );
}

#[test]
fn refuses_documents_that_are_not_json_canvas() {
    // Arrange
    let documents = [
        Data::List(vec![]),
        document(vec![node("a", "sticker", vec![])], vec![]),
        document(vec![node("a", "file", vec![])], vec![]),
        document(
            vec![node("a", "text", vec![]), node("a", "text", vec![])],
            vec![],
        ),
        document(
            vec![node("a", "text", vec![])],
            vec![edge("e", "a", "z", vec![])],
        ),
        document(
            vec![node("a", "text", vec![])],
            vec![edge("e", "a", "a", vec![("toSide", text("middle"))])],
        ),
    ];

    // Act
    let errors: Vec<_> = documents
        .into_iter()
        .map(|data| Canvas::from_data(data).err())
        .collect();

    // Assert
    assert_eq!(
        errors,
        vec![
            Some(InvalidCanvasError::Malformed),
            Some(InvalidCanvasError::Malformed),
            Some(InvalidCanvasError::Malformed),
            Some(InvalidCanvasError::RepeatedId("a".to_string())),
            Some(InvalidCanvasError::MissingNode("e".to_string())),
            Some(InvalidCanvasError::UnknownSide("middle".to_string())),
        ]
    );
}

#[test]
fn replacing_keeps_the_unknown_keys_of_nodes_and_edges_that_stay() {
    // Arrange
    let mut canvas = Canvas::from_data(document(
        vec![
            node(
                "a",
                "text",
                vec![("text", text("old")), ("styleAttributes", text("kept"))],
            ),
            node("b", "text", vec![("extra", text("dropped"))]),
        ],
        vec![edge("e", "a", "b", vec![("toEnd", text("none"))])],
    ))
    .expect("valid canvas");
    let moved = CanvasNode {
        x: 40,
        kind: CanvasNodeKind::Text {
            text: "new".to_string(),
        },
        ..canvas.nodes()[0].clone()
    };
    let added = CanvasNode {
        id: "c".to_string(),
        ..moved.clone()
    };
    let joined = CanvasEdge {
        to_node: "c".to_string(),
        ..canvas.edges()[0].clone()
    };

    // Act
    canvas
        .replace(vec![moved, added], vec![joined])
        .expect("valid change");

    // Assert
    assert_eq!(
        canvas.to_data(),
        document(
            vec![
                node(
                    "a",
                    "text",
                    vec![("text", text("new")), ("styleAttributes", text("kept"))]
                )
                .with_x(40),
                node("c", "text", vec![("text", text("new"))]).with_x(40),
            ],
            vec![edge("e", "a", "c", vec![("toEnd", text("none"))])],
        )
    );
}

#[test]
fn refuses_a_change_that_leaves_an_edge_without_its_node() {
    // Arrange
    let mut canvas = Canvas::from_data(document(
        vec![node("a", "text", vec![]), node("b", "text", vec![])],
        vec![edge("e", "a", "b", vec![])],
    ))
    .expect("valid canvas");
    let first = canvas.nodes()[0].clone();
    let edges = canvas.edges();

    // Act
    let result = canvas.replace(vec![first], edges);

    // Assert
    assert_eq!(
        result,
        Err(InvalidCanvasError::MissingNode("e".to_string()))
    );
    assert_eq!(canvas.nodes().len(), 2);
}

trait WithX {
    fn with_x(self, x: i64) -> Data;
}

impl WithX for Data {
    fn with_x(self, x: i64) -> Data {
        match self {
            Data::Map(entries) => Data::Map(
                entries
                    .into_iter()
                    .map(|(key, value)| match key.as_str() {
                        "x" => (key, Data::Number(x as f64)),
                        _ => (key, value),
                    })
                    .collect(),
            ),
            other => other,
        }
    }
}

fn document(nodes: Vec<Data>, edges: Vec<Data>) -> Data {
    Data::Map(vec![
        ("nodes".to_string(), Data::List(nodes)),
        ("edges".to_string(), Data::List(edges)),
    ])
}

fn node(id: &str, kind: &str, fields: Vec<(&str, Data)>) -> Data {
    let mut entries = vec![
        ("id".to_string(), text(id)),
        ("type".to_string(), text(kind)),
    ];
    let (texts, others): (Vec<_>, Vec<_>) = fields
        .into_iter()
        .partition(|(key, _)| ["text", "file", "subpath", "url", "label"].contains(key));
    entries.extend(
        texts
            .into_iter()
            .map(|(key, value)| (key.to_string(), value)),
    );
    for key in ["x", "y", "width", "height"] {
        entries.push((key.to_string(), Data::Number(0.0)));
    }
    entries.extend(
        others
            .into_iter()
            .map(|(key, value)| (key.to_string(), value)),
    );
    Data::Map(entries)
}

fn edge(id: &str, from: &str, to: &str, fields: Vec<(&str, Data)>) -> Data {
    let mut entries = vec![
        ("id".to_string(), text(id)),
        ("fromNode".to_string(), text(from)),
    ];
    let (before, after): (Vec<_>, Vec<_>) =
        fields.into_iter().partition(|(key, _)| *key == "fromSide");
    entries.extend(
        before
            .into_iter()
            .map(|(key, value)| (key.to_string(), value)),
    );
    entries.push(("toNode".to_string(), text(to)));
    entries.extend(
        after
            .into_iter()
            .map(|(key, value)| (key.to_string(), value)),
    );
    Data::Map(entries)
}

fn text(value: &str) -> Data {
    Data::Text(value.to_string())
}
