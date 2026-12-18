use std::collections::HashMap;

use super::{LinkResolver, WikiLinkParser};
use crate::domain::model::Note;
use crate::domain::value_object::NotePath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkGraph {
    pub nodes: Vec<GraphNode>,
    pub links: Vec<GraphLink>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphNode {
    pub id: String,
    pub resolved: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphLink {
    pub source: usize,
    pub target: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GraphBuilder;

impl GraphBuilder {
    pub fn build(&self, notes: &[Note]) -> LinkGraph {
        let mut sorted: Vec<&Note> = notes.iter().collect();
        sorted.sort_by(|left, right| left.path().as_str().cmp(right.path().as_str()));
        let paths: Vec<NotePath> = sorted.iter().map(|note| note.path().clone()).collect();
        let resolver = LinkResolver::new(&paths);
        let position: HashMap<&str, usize> = paths
            .iter()
            .enumerate()
            .map(|(at, path)| (path.as_str(), at))
            .collect();
        let mut edges: Vec<(usize, Target)> = Vec::new();
        for (source, note) in sorted.iter().enumerate() {
            for located in WikiLinkParser.parse(note.content()) {
                let target = located.link.target().trim();
                if target.is_empty() || is_attachment(target) {
                    continue;
                }
                match resolver.resolve_from(note.path().as_vault_path(), target) {
                    Some(path) => {
                        let at = position[path.as_str()];
                        if at != source {
                            edges.push((source, Target::Note(at)));
                        }
                    }
                    None => edges.push((source, Target::Missing(target.to_string()))),
                }
            }
        }
        let mut missing: Vec<String> = edges
            .iter()
            .filter_map(|(_, target)| match target {
                Target::Missing(name) => Some(name.clone()),
                Target::Note(_) => None,
            })
            .collect();
        missing.sort();
        missing.dedup();
        let mut links: Vec<GraphLink> = Vec::new();
        for (source, target) in edges {
            let target = match target {
                Target::Note(at) => at,
                Target::Missing(name) => {
                    paths.len() + missing.binary_search(&name).unwrap_or_default()
                }
            };
            let link = GraphLink { source, target };
            if !links.contains(&link) {
                links.push(link);
            }
        }
        let nodes = paths
            .iter()
            .map(|path| GraphNode {
                id: path.as_str().to_string(),
                resolved: true,
            })
            .chain(missing.into_iter().map(|id| GraphNode {
                id,
                resolved: false,
            }))
            .collect();
        LinkGraph { nodes, links }
    }
}

enum Target {
    Note(usize),
    Missing(String),
}

pub(crate) fn is_attachment(target: &str) -> bool {
    let name = target.rsplit('/').next().unwrap_or(target);
    name.rsplit_once('.')
        .is_some_and(|(_, extension)| !extension.eq_ignore_ascii_case("md"))
}
