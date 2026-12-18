use crate::domain::value_object::Data;

const WORKSPACES: &str = "workspaces";
const ACTIVE: &str = "active";
const MAIN: &str = "main";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SplitDirection {
    /// Panes side by side: Obsidian's `vertical` split.
    Row,
    /// Panes one above another: Obsidian's `horizontal` split.
    Column,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorkspacePane {
    pub tabs: Vec<String>,
    pub selected: Option<String>,
    pub stacked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorkspaceLayout {
    pub panes: Vec<WorkspacePane>,
    pub direction: SplitDirection,
    pub active: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidWorkspacesError {
    #[error("the workspaces file is not an object with a map of workspaces")]
    Malformed,
    #[error("there is no workspace named {0}")]
    NotFound(String),
}

/// Obsidian's `.obsidian/workspaces.json`: named layouts of the main area. The side panels
/// and every key Jade does not manage are kept as they are.
#[derive(Debug, Clone, PartialEq)]
pub struct Workspaces {
    document: Vec<(String, Data)>,
    workspaces: Vec<(String, Data)>,
    position: usize,
}

impl Workspaces {
    pub fn from_data(data: Data) -> Result<Self, InvalidWorkspacesError> {
        let mut document = match data {
            Data::Null => Vec::new(),
            Data::Map(entries) => entries,
            _ => return Err(InvalidWorkspacesError::Malformed),
        };
        let position = document
            .iter()
            .position(|(key, _)| key == WORKSPACES)
            .unwrap_or(document.len());
        let workspaces = match document.get(position) {
            None => Vec::new(),
            Some(_) => match document.remove(position).1 {
                Data::Map(entries) => entries,
                _ => return Err(InvalidWorkspacesError::Malformed),
            },
        };
        Ok(Self {
            document,
            workspaces,
            position,
        })
    }

    pub fn names(&self) -> Vec<String> {
        self.workspaces()
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub fn active(&self) -> Option<String> {
        let name = text(get(&self.document, ACTIVE))?;
        self.workspaces()
            .iter()
            .any(|(key, _)| key == name)
            .then(|| name.to_string())
    }

    pub fn layout(&self, name: &str) -> Result<WorkspaceLayout, InvalidWorkspacesError> {
        let workspace = self
            .workspaces()
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, workspace)| workspace)
            .ok_or_else(|| InvalidWorkspacesError::NotFound(name.to_string()))?;
        Ok(layout_of(
            workspace.get(MAIN).unwrap_or(&Data::Null),
            workspace.get(ACTIVE).and_then(Data::as_text),
        ))
    }

    /// Saves the layout under `name`, replacing its main area, and makes it the active one.
    pub fn save(&mut self, name: &str, layout: &WorkspaceLayout) {
        let (main, active_leaf) = main_of(layout);
        match self.workspaces.iter_mut().find(|(key, _)| key == name) {
            Some((_, Data::Map(entries))) => {
                set(entries, MAIN, main);
                set(entries, ACTIVE, Data::Text(active_leaf));
            }
            Some((_, other)) => {
                *other = workspace(main, active_leaf);
            }
            None => self
                .workspaces
                .push((name.to_string(), workspace(main, active_leaf))),
        }
        set(&mut self.document, ACTIVE, Data::Text(name.to_string()));
    }

    pub fn delete(&mut self, name: &str) -> Result<(), InvalidWorkspacesError> {
        let before = self.workspaces.len();
        self.workspaces.retain(|(key, _)| key != name);
        if self.workspaces.len() == before {
            return Err(InvalidWorkspacesError::NotFound(name.to_string()));
        }
        if text(get(&self.document, ACTIVE)) == Some(name) {
            self.document.retain(|(key, _)| key != ACTIVE);
        }
        Ok(())
    }

    pub fn set_active(&mut self, name: &str) -> Result<(), InvalidWorkspacesError> {
        if !self.workspaces().iter().any(|(key, _)| key == name) {
            return Err(InvalidWorkspacesError::NotFound(name.to_string()));
        }
        set(&mut self.document, ACTIVE, Data::Text(name.to_string()));
        Ok(())
    }

    pub fn to_data(&self) -> Data {
        let mut document = self.document.clone();
        document.insert(
            self.position.min(document.len()),
            (WORKSPACES.to_string(), Data::Map(self.workspaces.clone())),
        );
        Data::Map(document)
    }

    fn workspaces(&self) -> &[(String, Data)] {
        &self.workspaces
    }
}

fn layout_of(main: &Data, active_leaf: Option<&str>) -> WorkspaceLayout {
    let direction = match main.get("direction").and_then(Data::as_text) {
        Some("horizontal") => SplitDirection::Column,
        _ => SplitDirection::Row,
    };
    let mut groups = Vec::new();
    collect_groups(main, &mut groups);
    let mut panes = Vec::new();
    let mut active = 0;
    for group in groups {
        let leaves: Vec<&Data> = match kind(group) {
            Some("leaf") => vec![group],
            _ => group
                .get("children")
                .and_then(Data::as_list)
                .map(|items| items.iter().collect())
                .unwrap_or_default(),
        };
        let mut tabs: Vec<String> = Vec::new();
        for file in leaves.iter().filter_map(|leaf| file_of(leaf)) {
            if !tabs.contains(&file) {
                tabs.push(file);
            }
        }
        if tabs.is_empty() {
            continue;
        }
        let current = group
            .get("currentTab")
            .and_then(Data::as_number)
            .and_then(|index| leaves.get(index.max(0.0) as usize))
            .and_then(|leaf| file_of(leaf));
        if leaves.iter().any(|leaf| {
            leaf.get("id").and_then(Data::as_text) == active_leaf && active_leaf.is_some()
        }) {
            active = panes.len();
        }
        panes.push(WorkspacePane {
            selected: current.or_else(|| tabs.first().cloned()),
            stacked: group.get("stacked") == Some(&Data::Boolean(true)),
            tabs,
        });
    }
    WorkspaceLayout {
        panes,
        direction,
        active,
    }
}

fn collect_groups<'a>(node: &'a Data, groups: &mut Vec<&'a Data>) {
    match kind(node) {
        Some("tabs") | Some("leaf") => groups.push(node),
        Some("split") => {
            for child in node
                .get("children")
                .and_then(Data::as_list)
                .unwrap_or_default()
            {
                collect_groups(child, groups);
            }
        }
        _ => {}
    }
}

fn kind(node: &Data) -> Option<&str> {
    node.get("type").and_then(Data::as_text)
}

fn file_of(leaf: &Data) -> Option<String> {
    leaf.get("state")?
        .get("state")?
        .get("file")
        .and_then(Data::as_text)
        .map(str::to_string)
}

fn main_of(layout: &WorkspaceLayout) -> (Data, String) {
    let mut next = 0;
    let mut id = || {
        next += 1;
        Data::Text(format!("{next:016x}"))
    };
    let mut active_leaf = String::new();
    let mut groups = Vec::new();
    for (index, pane) in layout.panes.iter().enumerate() {
        let mut leaves = Vec::new();
        let mut current = 0;
        for (position, file) in pane.tabs.iter().enumerate() {
            let leaf_id = id();
            if pane.selected.as_ref() == Some(file) {
                current = position;
                if index == layout.active {
                    active_leaf = text(Some(&leaf_id)).unwrap_or_default().to_string();
                }
            }
            leaves.push(Data::Map(vec![
                ("id".to_string(), leaf_id),
                ("type".to_string(), Data::Text("leaf".to_string())),
                (
                    "state".to_string(),
                    Data::Map(vec![
                        ("type".to_string(), Data::Text(view_type(file).to_string())),
                        (
                            "state".to_string(),
                            Data::Map(vec![("file".to_string(), Data::Text(file.clone()))]),
                        ),
                    ]),
                ),
            ]));
        }
        let mut group = vec![
            ("id".to_string(), id()),
            ("type".to_string(), Data::Text("tabs".to_string())),
            ("children".to_string(), Data::List(leaves)),
            ("currentTab".to_string(), Data::Number(current as f64)),
        ];
        if pane.stacked {
            group.push(("stacked".to_string(), Data::Boolean(true)));
        }
        groups.push(Data::Map(group));
    }
    let direction = match layout.direction {
        SplitDirection::Row => "vertical",
        SplitDirection::Column => "horizontal",
    };
    let main = Data::Map(vec![
        ("id".to_string(), id()),
        ("type".to_string(), Data::Text("split".to_string())),
        ("children".to_string(), Data::List(groups)),
        ("direction".to_string(), Data::Text(direction.to_string())),
    ]);
    (main, active_leaf)
}

fn view_type(file: &str) -> &'static str {
    let extension = file
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "base" => "bases",
        "canvas" => "canvas",
        "pdf" => "pdf",
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "svg" | "webp" | "avif" => "image",
        _ => "markdown",
    }
}

fn workspace(main: Data, active_leaf: String) -> Data {
    Data::Map(vec![
        (MAIN.to_string(), main),
        (ACTIVE.to_string(), Data::Text(active_leaf)),
    ])
}

fn get<'a>(entries: &'a [(String, Data)], key: &str) -> Option<&'a Data> {
    entries
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn text(data: Option<&Data>) -> Option<&str> {
    data.and_then(Data::as_text)
}

fn set(entries: &mut Vec<(String, Data)>, key: &str, value: Data) {
    match entries.iter_mut().find(|(name, _)| name == key) {
        Some((_, existing)) => *existing = value,
        None => entries.push((key.to_string(), value)),
    }
}
