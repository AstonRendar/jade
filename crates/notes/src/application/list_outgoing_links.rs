use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::resolve_links::ResolvedLink;
use crate::domain::model::EntryKind;
use crate::domain::port::NoteRepository;
use crate::domain::service::link_graph::is_attachment;
use crate::domain::service::{LinkResolver, WikiLinkParser};
use crate::domain::value_object::{NotePath, VaultPath};

pub struct ListOutgoingLinksRequest {
    pub vault_root: String,
    pub from: String,
    pub text: String,
}

/// The notes a text links to, wikilinks and Markdown links alike, in order and without repeats.
pub struct ListOutgoingLinks<R> {
    repository: R,
}

impl<R: NoteRepository> ListOutgoingLinks<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: NoteRepository> UseCase for ListOutgoingLinks<R> {
    type Request = ListOutgoingLinksRequest;
    type Response = Vec<ResolvedLink>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let from = VaultPath::parse(&request.from)?;
        let paths: Vec<NotePath> = self
            .repository
            .list(&root)?
            .into_iter()
            .filter(|entry| entry.kind == EntryKind::Note)
            .filter_map(|entry| NotePath::from_vault_path(entry.path).ok())
            .collect();
        let resolver = LinkResolver::new(&paths);
        let mut links: Vec<ResolvedLink> = Vec::new();
        for located in WikiLinkParser.parse(&request.text) {
            let target = located.link.target().to_string();
            if target.is_empty()
                || is_attachment(&target)
                || links.iter().any(|link| link.target == target)
            {
                continue;
            }
            links.push(ResolvedLink {
                note: resolver.resolve_from(&from, &target),
                target,
            });
        }
        Ok(links)
    }
}
