use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings;
use crate::domain::model::EntryKind;
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::LinkResolver;
use crate::domain::value_object::{is_relative, join_relative, NotePath, VaultPath};

const EXTENSION: &str = ".md";

pub struct FollowLinkRequest {
    pub vault_root: String,
    pub target: String,
    /// The note the link is in: a bare missing target is created where new notes go.
    pub from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FollowedLink {
    pub note: NotePath,
    pub created: bool,
}

pub struct FollowLink<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> FollowLink<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for FollowLink<R, F> {
    type Request = FollowLinkRequest;
    type Response = FollowedLink;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let paths: Vec<NotePath> = self
            .repository
            .list(&root)?
            .into_iter()
            .filter(|entry| entry.kind == EntryKind::Note)
            .filter_map(|entry| NotePath::from_vault_path(entry.path).ok())
            .collect();
        let from = request
            .from
            .as_deref()
            .and_then(|from| VaultPath::parse(from).ok());
        let resolver = LinkResolver::new(&paths);
        let resolved = match &from {
            Some(from) => resolver.resolve_from(from, &request.target),
            None => resolver.resolve(&request.target),
        };
        if let Some(note) = resolved {
            return Ok(FollowedLink {
                note,
                created: false,
            });
        }
        let target = match &from {
            Some(from) if is_relative(&request.target) => join_relative(from, &request.target)
                .ok_or_else(|| NotesError::InvalidPath(request.target.clone()))?,
            _ => request.target.trim().to_string(),
        };
        let target = target.as_str();
        let folder = if target.contains('/') {
            None
        } else {
            obsidian_settings::new_note_folder(
                &self.repository,
                &self.format,
                &root,
                request.from.as_deref(),
            )
        };
        let note = note_path_for(folder.as_ref(), target)?;
        self.repository.write(&root, &note, "")?;
        Ok(FollowedLink {
            note,
            created: true,
        })
    }
}

fn note_path_for(folder: Option<&VaultPath>, target: &str) -> Result<NotePath, NotesError> {
    let has_extension = target.to_lowercase().ends_with(EXTENSION);
    let name = if has_extension {
        target.to_string()
    } else {
        format!("{target}{EXTENSION}")
    };
    let raw = match folder {
        Some(folder) => format!("{}/{name}", folder.as_str()),
        None => name,
    };
    Ok(NotePath::parse(&raw)?)
}
