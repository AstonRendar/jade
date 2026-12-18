use jade_notes::application::error::NotesError;
use jade_notes::application::find_outgoing_mentions::OutgoingMention;
use jade_notes::application::follow_link::FollowedLink;
use jade_notes::application::list_properties::PropertySummary;
use jade_notes::application::list_tags::TagSummary;
use jade_notes::application::open_dated_note::DatedNote;
use jade_notes::application::open_vault::VaultInfo;
use jade_notes::application::query_base::QueryBaseResponse;
use jade_notes::application::resolve_links::ResolvedLink;
use jade_notes::domain::model::WorkspaceLayout;
use jade_notes::domain::service::{Backlink, LinkGraph, Mention, SearchHit};
use jade_notes::domain::value_object::Data;
use jade_notes::infrastructure::FsSnapshotStore;
use tempfile::TempDir;

#[derive(Debug, cucumber::World)]
#[world(init = Self::new)]
pub struct NotesWorld {
    vault: TempDir,
    snapshots: TempDir,
    pub opened: Option<VaultInfo>,
    pub last_error: Option<NotesError>,
    pub followed: Option<FollowedLink>,
    pub backlinks: Vec<Backlink>,
    pub resolved: Vec<ResolvedLink>,
    pub hits: Vec<SearchHit>,
    pub last_vault_name: Option<String>,
    pub base: Option<QueryBaseResponse>,
    pub attachment: Option<(String, String)>,
    pub properties: Vec<(String, Data)>,
    pub written: String,
    pub summaries: Vec<PropertySummary>,
    pub changed: usize,
    pub tags: Vec<TagSummary>,
    pub daily: Option<DatedNote>,
    pub mentions: Vec<Mention>,
    pub linked: Option<bool>,
    pub mentioned: Option<String>,
    pub outgoing: Vec<OutgoingMention>,
    pub graph: Option<LinkGraph>,
    pub workspace: Option<WorkspaceLayout>,
}

impl NotesWorld {
    fn new() -> Self {
        Self {
            vault: tempfile::tempdir().expect("vault folder is created"),
            snapshots: tempfile::tempdir().expect("snapshots folder is created"),
            opened: None,
            last_error: None,
            followed: None,
            backlinks: Vec::new(),
            resolved: Vec::new(),
            hits: Vec::new(),
            last_vault_name: None,
            base: None,
            attachment: None,
            properties: Vec::new(),
            written: String::new(),
            summaries: Vec::new(),
            changed: 0,
            tags: Vec::new(),
            daily: None,
            mentions: Vec::new(),
            linked: None,
            mentioned: None,
            outgoing: Vec::new(),
            graph: None,
            workspace: None,
        }
    }

    pub fn root(&self) -> String {
        self.vault.path().display().to_string()
    }

    pub fn snapshot_store(&self) -> FsSnapshotStore {
        FsSnapshotStore::new(self.snapshots.path().to_path_buf())
    }

    pub fn folder_name(&self) -> String {
        self.vault
            .path()
            .file_name()
            .expect("vault has a name")
            .to_string_lossy()
            .into_owned()
    }

    pub fn record<T>(&mut self, result: Result<T, NotesError>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.last_error = Some(error);
                None
            }
        }
    }
}
