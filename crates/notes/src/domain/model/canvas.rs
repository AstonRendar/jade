use std::collections::HashSet;

use crate::domain::value_object::Data;

const NODES: &str = "nodes";
const EDGES: &str = "edges";
const ID: &str = "id";
const TYPE: &str = "type";
const X: &str = "x";
const Y: &str = "y";
const WIDTH: &str = "width";
const HEIGHT: &str = "height";
const COLOR: &str = "color";
const TEXT: &str = "text";
const FILE: &str = "file";
const SUBPATH: &str = "subpath";
const URL: &str = "url";
const LINK: &str = "link";
const GROUP: &str = "group";
const LABEL: &str = "label";
const FROM_NODE: &str = "fromNode";
const FROM_SIDE: &str = "fromSide";
const TO_NODE: &str = "toNode";
const TO_SIDE: &str = "toSide";
const NODE_KEYS: [&str; 12] = [
    ID, TYPE, X, Y, WIDTH, HEIGHT, COLOR, TEXT, FILE, SUBPATH, URL, LABEL,
];
const EDGE_KEYS: [&str; 7] = [ID, FROM_NODE, FROM_SIDE, TO_NODE, TO_SIDE, LABEL, COLOR];
const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

/// A card of a canvas, placed by its top-left corner and size.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CanvasNode {
    pub id: String,
    pub kind: CanvasNodeKind,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CanvasNodeKind {
    Text {
        text: String,
    },
    File {
        file: String,
        subpath: Option<String>,
    },
    Link {
        url: String,
    },
    Group {
        label: Option<String>,
    },
}

/// A connection between two cards, optionally from and to one of their sides.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CanvasEdge {
    pub id: String,
    pub from_node: String,
    pub from_side: Option<String>,
    pub to_node: String,
    pub to_side: Option<String>,
    pub label: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidCanvasError {
    #[error("the canvas is not JSON Canvas")]
    Malformed,
    #[error("`{0}` is used by more than one node or edge")]
    RepeatedId(String),
    #[error("edge `{0}` joins a node the canvas does not have")]
    MissingNode(String),
    #[error("`{0}` is not a side of a node")]
    UnknownSide(String),
}

/// A JSON Canvas file (`.canvas`); keys Jade does not know are kept, per node and edge id.
#[derive(Debug, Clone, PartialEq)]
pub struct Canvas {
    document: Vec<(String, Data)>,
    nodes: Vec<(CanvasNode, Vec<(String, Data)>)>,
    edges: Vec<(CanvasEdge, Vec<(String, Data)>)>,
}

impl Canvas {
    pub fn from_data(data: Data) -> Result<Self, InvalidCanvasError> {
        let entries = match data {
            Data::Null => Vec::new(),
            Data::Map(entries) => entries,
            _ => return Err(InvalidCanvasError::Malformed),
        };
        let mut document = Vec::new();
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        for (key, value) in entries {
            match key.as_str() {
                NODES => nodes = list_of(value, node_of)?,
                EDGES => edges = list_of(value, edge_of)?,
                _ => document.push((key, value)),
            }
        }
        let canvas = Self {
            document,
            nodes,
            edges,
        };
        canvas.validate()?;
        Ok(canvas)
    }

    pub fn nodes(&self) -> Vec<CanvasNode> {
        self.nodes.iter().map(|(node, _)| node.clone()).collect()
    }

    pub fn edges(&self) -> Vec<CanvasEdge> {
        self.edges.iter().map(|(edge, _)| edge.clone()).collect()
    }

    /// Replaces the nodes and edges, keeping the unknown keys of those whose id stays.
    pub fn replace(
        &mut self,
        nodes: Vec<CanvasNode>,
        edges: Vec<CanvasEdge>,
    ) -> Result<(), InvalidCanvasError> {
        let replaced = Self {
            document: self.document.clone(),
            nodes: nodes
                .into_iter()
                .map(|node| {
                    let extra = extra_of(&self.nodes, |kept| kept.id == node.id);
                    (node, extra)
                })
                .collect(),
            edges: edges
                .into_iter()
                .map(|edge| {
                    let extra = extra_of(&self.edges, |kept| kept.id == edge.id);
                    (edge, extra)
                })
                .collect(),
        };
        replaced.validate()?;
        *self = replaced;
        Ok(())
    }

    pub fn to_data(&self) -> Data {
        let mut document = vec![
            (
                NODES.to_string(),
                Data::List(
                    self.nodes
                        .iter()
                        .map(|(node, extra)| node_data(node, extra))
                        .collect(),
                ),
            ),
            (
                EDGES.to_string(),
                Data::List(
                    self.edges
                        .iter()
                        .map(|(edge, extra)| edge_data(edge, extra))
                        .collect(),
                ),
            ),
        ];
        document.extend(self.document.iter().cloned());
        Data::Map(document)
    }

    fn validate(&self) -> Result<(), InvalidCanvasError> {
        let mut ids = HashSet::new();
        let node_ids = self.nodes.iter().map(|(node, _)| &node.id);
        let edge_ids = self.edges.iter().map(|(edge, _)| &edge.id);
        if let Some(id) = node_ids.clone().chain(edge_ids).find(|id| !ids.insert(*id)) {
            return Err(InvalidCanvasError::RepeatedId(id.clone()));
        }
        let nodes: HashSet<&String> = node_ids.collect();
        for (edge, _) in &self.edges {
            if !nodes.contains(&edge.from_node) || !nodes.contains(&edge.to_node) {
                return Err(InvalidCanvasError::MissingNode(edge.id.clone()));
            }
            for side in [&edge.from_side, &edge.to_side].into_iter().flatten() {
                if !SIDES.contains(&side.as_str()) {
                    return Err(InvalidCanvasError::UnknownSide(side.clone()));
                }
            }
        }
        Ok(())
    }
}

type Parsed<T> = Result<(T, Vec<(String, Data)>), InvalidCanvasError>;

fn list_of<T>(
    value: Data,
    parse: fn(Vec<(String, Data)>) -> Parsed<T>,
) -> Result<Vec<(T, Vec<(String, Data)>)>, InvalidCanvasError> {
    match value {
        Data::List(items) => items
            .into_iter()
            .map(|item| match item {
                Data::Map(entries) => parse(entries),
                _ => Err(InvalidCanvasError::Malformed),
            })
            .collect(),
        _ => Err(InvalidCanvasError::Malformed),
    }
}

fn node_of(entries: Vec<(String, Data)>) -> Parsed<CanvasNode> {
    let data = Data::Map(entries);
    let kind = match text_of(&data, TYPE).as_deref() {
        Some(TEXT) => CanvasNodeKind::Text {
            text: text_of(&data, TEXT).unwrap_or_default(),
        },
        Some(FILE) => CanvasNodeKind::File {
            file: text_of(&data, FILE).ok_or(InvalidCanvasError::Malformed)?,
            subpath: text_of(&data, SUBPATH),
        },
        Some(LINK) => CanvasNodeKind::Link {
            url: text_of(&data, URL).ok_or(InvalidCanvasError::Malformed)?,
        },
        Some(GROUP) => CanvasNodeKind::Group {
            label: text_of(&data, LABEL),
        },
        _ => return Err(InvalidCanvasError::Malformed),
    };
    let node = CanvasNode {
        id: text_of(&data, ID).ok_or(InvalidCanvasError::Malformed)?,
        kind,
        x: number_of(&data, X)?,
        y: number_of(&data, Y)?,
        width: number_of(&data, WIDTH)?,
        height: number_of(&data, HEIGHT)?,
        color: text_of(&data, COLOR),
    };
    Ok((node, unknown_keys(data, &NODE_KEYS)))
}

fn edge_of(entries: Vec<(String, Data)>) -> Parsed<CanvasEdge> {
    let data = Data::Map(entries);
    let required = |key| text_of(&data, key).ok_or(InvalidCanvasError::Malformed);
    let edge = CanvasEdge {
        id: required(ID)?,
        from_node: required(FROM_NODE)?,
        from_side: text_of(&data, FROM_SIDE),
        to_node: required(TO_NODE)?,
        to_side: text_of(&data, TO_SIDE),
        label: text_of(&data, LABEL),
        color: text_of(&data, COLOR),
    };
    Ok((edge, unknown_keys(data, &EDGE_KEYS)))
}

fn node_data(node: &CanvasNode, extra: &[(String, Data)]) -> Data {
    let (kind, fields) = match &node.kind {
        CanvasNodeKind::Text { text } => (TEXT, vec![(TEXT, Some(text.clone()))]),
        CanvasNodeKind::File { file, subpath } => (
            FILE,
            vec![(FILE, Some(file.clone())), (SUBPATH, subpath.clone())],
        ),
        CanvasNodeKind::Link { url } => (LINK, vec![(URL, Some(url.clone()))]),
        CanvasNodeKind::Group { label } => (GROUP, vec![(LABEL, label.clone())]),
    };
    let mut entries = vec![
        (ID.to_string(), Data::Text(node.id.clone())),
        (TYPE.to_string(), Data::Text(kind.to_string())),
    ];
    entries.extend(texts(fields));
    for (key, value) in [
        (X, node.x),
        (Y, node.y),
        (WIDTH, node.width),
        (HEIGHT, node.height),
    ] {
        entries.push((key.to_string(), Data::Number(value as f64)));
    }
    entries.extend(texts(vec![(COLOR, node.color.clone())]));
    entries.extend(extra.iter().cloned());
    Data::Map(entries)
}

fn edge_data(edge: &CanvasEdge, extra: &[(String, Data)]) -> Data {
    let mut entries = texts(vec![
        (ID, Some(edge.id.clone())),
        (FROM_NODE, Some(edge.from_node.clone())),
        (FROM_SIDE, edge.from_side.clone()),
        (TO_NODE, Some(edge.to_node.clone())),
        (TO_SIDE, edge.to_side.clone()),
        (LABEL, edge.label.clone()),
        (COLOR, edge.color.clone()),
    ]);
    entries.extend(extra.iter().cloned());
    Data::Map(entries)
}

fn texts(fields: Vec<(&str, Option<String>)>) -> Vec<(String, Data)> {
    fields
        .into_iter()
        .filter_map(|(key, value)| value.map(|value| (key.to_string(), Data::Text(value))))
        .collect()
}

fn text_of(data: &Data, key: &str) -> Option<String> {
    data.get(key).and_then(Data::as_text).map(str::to_string)
}

fn number_of(data: &Data, key: &str) -> Result<i64, InvalidCanvasError> {
    data.get(key)
        .and_then(Data::as_number)
        .filter(|number| number.is_finite())
        .map(|number| number.round() as i64)
        .ok_or(InvalidCanvasError::Malformed)
}

fn unknown_keys(data: Data, known: &[&str]) -> Vec<(String, Data)> {
    match data {
        Data::Map(entries) => entries
            .into_iter()
            .filter(|(key, _)| !known.contains(&key.as_str()))
            .collect(),
        _ => Vec::new(),
    }
}

fn extra_of<T>(
    kept: &[(T, Vec<(String, Data)>)],
    same: impl Fn(&T) -> bool,
) -> Vec<(String, Data)> {
    kept.iter()
        .find(|(item, _)| same(item))
        .map(|(_, extra)| extra.clone())
        .unwrap_or_default()
}
