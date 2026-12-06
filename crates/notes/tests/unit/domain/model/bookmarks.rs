use jade_notes::domain::model::{Bookmark, Bookmarks, InvalidBookmarksError, NewBookmark};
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

fn file(path: &str) -> Data {
    map(vec![
        ("type", text("file")),
        ("ctime", Data::Number(1.0)),
        ("path", text(path)),
    ])
}

fn group(title: &str, items: Vec<Data>) -> Data {
    map(vec![
        ("type", text("group")),
        ("ctime", Data::Number(1.0)),
        ("items", Data::List(items)),
        ("title", text(title)),
    ])
}

fn document() -> Bookmarks {
    Bookmarks::from_data(map(vec![(
        "items",
        Data::List(vec![
            file("a.md"),
            group("Reading", vec![file("b.md"), file("c.md")]),
            map(vec![("type", text("graph")), ("title", text("Graph"))]),
        ]),
    )]))
    .expect("well formed")
}

fn paths(items: &[Bookmark]) -> Vec<String> {
    items
        .iter()
        .map(|item| match &item.path {
            Some(path) => path.clone(),
            None => format!(
                "{}[{}]",
                item.title.clone().unwrap_or_default(),
                paths(&item.items).join(",")
            ),
        })
        .collect()
}

#[test]
fn reads_files_groups_and_kinds_it_does_not_know() {
    // Arrange
    let bookmarks = document();

    // Act
    let items = bookmarks.items();

    // Assert
    assert_eq!(paths(&items), ["a.md", "Reading[b.md,c.md]", "Graph[]"]);
    assert_eq!(items[2].kind, "graph");
}

#[test]
fn a_missing_file_has_no_bookmarks_and_a_malformed_one_is_refused() {
    // Arrange
    let malformed = [
        Data::List(Vec::new()),
        map(vec![("items", text("x"))]),
        map(vec![("items", Data::List(vec![text("x")]))]),
        map(vec![(
            "items",
            Data::List(vec![map(vec![
                ("type", text("group")),
                ("items", text("x")),
            ])]),
        )]),
    ];

    // Act
    let empty = Bookmarks::from_data(Data::Null).expect("empty");
    let refused: Vec<_> = malformed.into_iter().map(Bookmarks::from_data).collect();

    // Assert
    assert!(empty.items().is_empty());
    assert!(refused
        .iter()
        .all(|result| *result == Err(InvalidBookmarksError::Malformed)));
}

#[test]
fn adds_every_kind_with_its_creation_time() {
    // Arrange
    let mut bookmarks = Bookmarks::from_data(Data::Null).expect("empty");

    // Act
    bookmarks
        .add(
            &[],
            NewBookmark::Group {
                title: "Later".to_string(),
            },
            5.0,
        )
        .expect("group added");
    for new in [
        NewBookmark::File {
            path: "a.md".to_string(),
            subpath: Some("#Intro".to_string()),
        },
        NewBookmark::Folder {
            path: "projects".to_string(),
        },
        NewBookmark::Search {
            query: "tag:#idea".to_string(),
        },
    ] {
        bookmarks.add(&[0], new, 7.0).expect("added to the group");
    }

    // Assert
    assert_eq!(
        bookmarks.to_data(),
        map(vec![(
            "items",
            Data::List(vec![map(vec![
                ("type", text("group")),
                ("ctime", Data::Number(5.0)),
                (
                    "items",
                    Data::List(vec![
                        map(vec![
                            ("type", text("file")),
                            ("ctime", Data::Number(7.0)),
                            ("path", text("a.md")),
                            ("subpath", text("#Intro")),
                        ]),
                        map(vec![
                            ("type", text("folder")),
                            ("ctime", Data::Number(7.0)),
                            ("path", text("projects")),
                        ]),
                        map(vec![
                            ("type", text("search")),
                            ("ctime", Data::Number(7.0)),
                            ("query", text("tag:#idea")),
                        ]),
                    ])
                ),
                ("title", text("Later")),
            ])])
        )])
    );
}

#[test]
fn removes_a_bookmark_inside_a_group_keeping_the_rest() {
    // Arrange
    let mut bookmarks = document();

    // Act
    bookmarks.remove(&[1, 0]).expect("removed");

    // Assert
    assert_eq!(
        paths(&bookmarks.items()),
        ["a.md", "Reading[c.md]", "Graph[]"]
    );
}

#[test]
fn moves_bookmarks_before_others_into_groups_and_out_of_them() {
    // Arrange
    let moves: [(&[usize], &[usize], &[&str]); 4] = [
        (&[0], &[1, 0], &["Reading[a.md,b.md,c.md]", "Graph[]"]),
        (&[0], &[3], &["Reading[b.md,c.md]", "Graph[]", "a.md"]),
        (&[1, 1], &[0], &["c.md", "a.md", "Reading[b.md]", "Graph[]"]),
        (&[2], &[1, 2], &["a.md", "Reading[b.md,c.md,Graph[]]"]),
    ];

    for (from, to, expected) in moves {
        let mut bookmarks = document();

        // Act
        bookmarks.move_to(from, to).expect("moved");

        // Assert
        assert_eq!(paths(&bookmarks.items()), expected, "{from:?} → {to:?}");
    }
}

#[test]
fn refuses_positions_that_do_not_exist_and_moving_a_group_into_itself() {
    // Arrange
    let mut bookmarks = document();

    // Act
    let results = [
        bookmarks.remove(&[7]),
        bookmarks.remove(&[]),
        bookmarks.add(
            &[0],
            NewBookmark::Search {
                query: "x".to_string(),
            },
            1.0,
        ),
        bookmarks.move_to(&[1], &[1, 0]),
        bookmarks.move_to(&[0], &[9]),
        bookmarks.move_to(&[0], &[]),
    ];

    // Assert
    assert_eq!(
        results,
        [
            Err(InvalidBookmarksError::NoSuchPosition(vec![7])),
            Err(InvalidBookmarksError::NoSuchPosition(vec![])),
            Err(InvalidBookmarksError::NoSuchPosition(vec![0])),
            Err(InvalidBookmarksError::IntoItself),
            Err(InvalidBookmarksError::NoSuchPosition(vec![9])),
            Err(InvalidBookmarksError::NoSuchPosition(vec![])),
        ]
    );
    assert_eq!(bookmarks, document());
}
