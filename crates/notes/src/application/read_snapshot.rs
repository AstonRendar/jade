use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::Snapshot;
use crate::domain::port::SnapshotStore;
use crate::domain::value_object::NotePath;

pub struct ReadSnapshotRequest {
    pub vault_root: String,
    pub path: String,
    pub taken_at: i64,
}

pub struct ReadSnapshot<S> {
    store: S,
}

impl<S: SnapshotStore> ReadSnapshot<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }
}

impl<S: SnapshotStore> UseCase for ReadSnapshot<S> {
    type Request = ReadSnapshotRequest;
    type Response = String;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let snapshot = Snapshot::new(NotePath::parse(&request.path)?, request.taken_at);
        Ok(self.store.read(&root, &snapshot)?)
    }
}
