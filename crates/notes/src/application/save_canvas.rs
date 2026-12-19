use jade_shared::application::use_case::UseCase;

use super::canvas_file::{self, canvas_path};
use super::error::{vault_root, NotesError};
use crate::domain::model::{CanvasEdge, CanvasNode, CanvasNodeKind};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::Data;

pub struct SaveCanvasRequest {
    pub vault_root: String,
    pub path: String,
    pub nodes: Vec<CanvasNodeRequest>,
    pub edges: Vec<CanvasEdgeRequest>,
}

/// A node as JSON Canvas writes it: `kind` is `text`, `file`, `link` or `group`.
pub struct CanvasNodeRequest {
    pub id: String,
    pub kind: String,
    pub text: Option<String>,
    pub file: Option<String>,
    pub subpath: Option<String>,
    pub url: Option<String>,
    pub label: Option<String>,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
    pub color: Option<String>,
}

pub struct CanvasEdgeRequest {
    pub id: String,
    pub from_node: String,
    pub from_side: Option<String>,
    pub to_node: String,
    pub to_side: Option<String>,
    pub label: Option<String>,
    pub color: Option<String>,
}

/// Writes a canvas's nodes and edges, keeping what Jade does not know about each of them.
pub struct SaveCanvas<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SaveCanvas<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SaveCanvas<R, F> {
    type Request = SaveCanvasRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let path = canvas_path(&request.path)?;
        let nodes = request
            .nodes
            .into_iter()
            .map(node_of)
            .collect::<Result<Vec<_>, _>>()?;
        let edges = request.edges.into_iter().map(edge_of).collect();
        let mut canvas = canvas_file::load(
            &self.repository,
            &self.format,
            &root,
            &path,
            Some(Data::Null),
        )?;
        canvas.replace(nodes, edges)?;
        canvas_file::save(&self.repository, &root, &path, &canvas)
    }
}

fn node_of(request: CanvasNodeRequest) -> Result<CanvasNode, NotesError> {
    let missing = |field: &str| NotesError::InvalidCanvas(format!("{} {field}", request.id));
    let kind = match request.kind.as_str() {
        "text" => CanvasNodeKind::Text {
            text: request.text.clone().unwrap_or_default(),
        },
        "file" => CanvasNodeKind::File {
            file: request.file.clone().ok_or_else(|| missing("file"))?,
            subpath: request.subpath.clone(),
        },
        "link" => CanvasNodeKind::Link {
            url: request.url.clone().ok_or_else(|| missing("url"))?,
        },
        "group" => CanvasNodeKind::Group {
            label: request.label.clone(),
        },
        other => return Err(NotesError::InvalidCanvas(other.to_string())),
    };
    Ok(CanvasNode {
        id: request.id,
        kind,
        x: request.x,
        y: request.y,
        width: request.width,
        height: request.height,
        color: request.color,
    })
}

fn edge_of(request: CanvasEdgeRequest) -> CanvasEdge {
    CanvasEdge {
        id: request.id,
        from_node: request.from_node,
        from_side: request.from_side,
        to_node: request.to_node,
        to_side: request.to_side,
        label: request.label,
        color: request.color,
    }
}
