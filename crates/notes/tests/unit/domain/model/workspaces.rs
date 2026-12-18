use jade_notes::domain::model::{
    InvalidWorkspacesError, SplitDirection, WorkspaceLayout, WorkspacePane, Workspaces,
};
use jade_notes::domain::value_object::Data;

#[test]
fn reads_the_layouts_obsidian_saved() {
    // Arrange
    let workspaces = Workspaces::from_data(obsidian_file()).expect("valid workspaces");

    // Act
    let layout = workspaces.layout("Writing");

    // Assert
    assert_eq!(workspaces.names(), vec!["Writing", "Empty"]);
    assert_eq!(workspaces.active(), Some("Writing".to_string()));
    assert_eq!(
        layout,
        Ok(WorkspaceLayout {
            panes: vec![
                pane(&["plan.md", "ideas.md"], "ideas.md", false),
                pane(&["map.png"], "map.png", true),
            ],
            direction: SplitDirection::Row,
            active: 1,
        })
    );
    assert_eq!(
        workspaces.layout("Empty"),
        Ok(WorkspaceLayout {
            panes: vec![],
            direction: SplitDirection::Column,
            active: 0,
        })
    );
}

#[test]
fn saves_a_layout_that_reads_back_keeping_the_side_panels_and_other_keys() {
    // Arrange
    let mut workspaces = Workspaces::from_data(obsidian_file()).expect("valid workspaces");
    let layout = WorkspaceLayout {
        panes: vec![
            pane(&["a.md"], "a.md", false),
            pane(&["b.base", "c.md"], "c.md", true),
        ],
        direction: SplitDirection::Column,
        active: 1,
    };

    // Act
    workspaces.save("Writing", &layout);
    workspaces.save("Reading", &layout);
    let saved = Workspaces::from_data(workspaces.to_data()).expect("valid workspaces");

    // Assert
    assert_eq!(saved.names(), vec!["Writing", "Empty", "Reading"]);
    assert_eq!(saved.active(), Some("Reading".to_string()));
    assert_eq!(saved.layout("Writing"), Ok(layout.clone()));
    assert_eq!(saved.layout("Reading"), Ok(layout));
    let document = saved.to_data();
    assert_eq!(
        workspace(&document, "Writing").get("left"),
        Some(&text("side panel"))
    );
    assert_eq!(document.get("version"), Some(&Data::Number(1.0)));
}

#[test]
fn deletes_and_activates_workspaces_by_name() {
    // Arrange
    let mut workspaces = Workspaces::from_data(obsidian_file()).expect("valid workspaces");

    // Act
    let missing = workspaces.delete("Nowhere");
    workspaces.delete("Writing").expect("deleted");
    let activated = workspaces.set_active("Empty");

    // Assert
    assert_eq!(
        missing,
        Err(InvalidWorkspacesError::NotFound("Nowhere".to_string()))
    );
    assert_eq!(activated, Ok(()));
    assert_eq!(workspaces.names(), vec!["Empty"]);
    assert_eq!(workspaces.active(), Some("Empty".to_string()));
    assert_eq!(
        workspaces.set_active("Writing"),
        Err(InvalidWorkspacesError::NotFound("Writing".to_string()))
    );
}

#[test]
fn starts_empty_without_a_file_and_rejects_malformed_ones() {
    // Arrange
    let documents = [
        Data::Null,
        text("nope"),
        map(vec![("workspaces", Data::List(vec![]))]),
    ];

    // Act
    let results: Vec<Result<Vec<String>, InvalidWorkspacesError>> = documents
        .into_iter()
        .map(|data| Workspaces::from_data(data).map(|workspaces| workspaces.names()))
        .collect();

    // Assert
    assert_eq!(
        results,
        vec![
            Ok(vec![]),
            Err(InvalidWorkspacesError::Malformed),
            Err(InvalidWorkspacesError::Malformed),
        ]
    );
}

fn pane(tabs: &[&str], selected: &str, stacked: bool) -> WorkspacePane {
    WorkspacePane {
        tabs: tabs.iter().map(|tab| tab.to_string()).collect(),
        selected: Some(selected.to_string()),
        stacked,
    }
}

fn workspace<'a>(document: &'a Data, name: &str) -> &'a Data {
    document
        .get("workspaces")
        .and_then(|workspaces| workspaces.get(name))
        .expect("the workspace exists")
}

fn obsidian_file() -> Data {
    map(vec![
        (
            "workspaces",
            map(vec![
                (
                    "Writing",
                    map(vec![
                        (
                            "main",
                            map(vec![
                                ("id", text("m")),
                                ("type", text("split")),
                                (
                                    "children",
                                    Data::List(vec![
                                        tabs(
                                            vec![
                                                leaf("l1", "plan.md"),
                                                leaf("l2", "ideas.md"),
                                                graph(),
                                            ],
                                            1,
                                            false,
                                        ),
                                        map(vec![
                                            ("id", text("s")),
                                            ("type", text("split")),
                                            (
                                                "children",
                                                Data::List(vec![tabs(
                                                    vec![leaf("l3", "map.png")],
                                                    0,
                                                    true,
                                                )]),
                                            ),
                                            ("direction", text("horizontal")),
                                        ]),
                                    ]),
                                ),
                                ("direction", text("vertical")),
                            ]),
                        ),
                        ("left", text("side panel")),
                        ("active", text("l3")),
                    ]),
                ),
                (
                    "Empty",
                    map(vec![(
                        "main",
                        map(vec![
                            ("type", text("split")),
                            ("children", Data::List(vec![tabs(vec![graph()], 0, false)])),
                            ("direction", text("horizontal")),
                        ]),
                    )]),
                ),
            ]),
        ),
        ("active", text("Writing")),
        ("version", Data::Number(1.0)),
    ])
}

fn tabs(leaves: Vec<Data>, current: usize, stacked: bool) -> Data {
    let mut entries = vec![
        ("id", text("t")),
        ("type", text("tabs")),
        ("children", Data::List(leaves)),
        ("currentTab", Data::Number(current as f64)),
    ];
    if stacked {
        entries.push(("stacked", Data::Boolean(true)));
    }
    map(entries)
}

fn leaf(id: &str, file: &str) -> Data {
    map(vec![
        ("id", text(id)),
        ("type", text("leaf")),
        (
            "state",
            map(vec![
                ("type", text("markdown")),
                (
                    "state",
                    map(vec![("file", text(file)), ("mode", text("source"))]),
                ),
            ]),
        ),
    ])
}

fn graph() -> Data {
    map(vec![
        ("id", text("g")),
        ("type", text("leaf")),
        (
            "state",
            map(vec![("type", text("graph")), ("state", map(vec![]))]),
        ),
    ])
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
