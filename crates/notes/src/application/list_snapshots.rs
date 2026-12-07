use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::Snapshot;
use crate::domain::port::SnapshotStore;

pub struct ListSnapshotsRequest {
    pub vault_root: String,
}

pub struct ListSnapshots<S> {
    store: S,
}

impl<S: SnapshotStore> ListSnapshots<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }
}

impl<S: SnapshotStore> UseCase for ListSnapshots<S> {
    type Request = ListSnapshotsRequest;
    type Response = Vec<Snapshot>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let mut snapshots = self.store.list(&root)?;
        snapshots.sort_by(|a, b| {
            a.path()
                .as_str()
                .cmp(b.path().as_str())
                .then(b.taken_at().cmp(&a.taken_at()))
        });
        Ok(snapshots)
    }
}
