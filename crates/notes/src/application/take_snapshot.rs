use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::Snapshot;
use crate::domain::port::{Clock, SnapshotStore};
use crate::domain::service::SnapshotPolicy;
use crate::domain::value_object::NotePath;

pub struct TakeSnapshotRequest {
    pub vault_root: String,
    pub path: String,
    pub content: String,
}

pub struct TakeSnapshot<S, C> {
    store: S,
    clock: C,
    policy: SnapshotPolicy,
}

impl<S: SnapshotStore, C: Clock> TakeSnapshot<S, C> {
    pub fn new(store: S, clock: C) -> Self {
        Self {
            store,
            clock,
            policy: SnapshotPolicy::default(),
        }
    }
}

impl<S: SnapshotStore, C: Clock> UseCase for TakeSnapshot<S, C> {
    type Request = TakeSnapshotRequest;
    type Response = bool;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let path = NotePath::parse(&request.path)?;
        let now = self.clock.now();
        let mut kept = Vec::new();
        for snapshot in self.store.list_of(&root, &path)? {
            if self.policy.is_expired(snapshot.taken_at(), now) {
                self.store.delete(&root, &snapshot)?;
            } else {
                kept.push(snapshot);
            }
        }
        let latest = kept.into_iter().max_by_key(Snapshot::taken_at);
        if !self
            .policy
            .is_due(latest.as_ref().map(Snapshot::taken_at), now)
        {
            return Ok(false);
        }
        if let Some(latest) = latest {
            if self.store.read(&root, &latest)? == request.content {
                return Ok(false);
            }
        }
        self.store
            .save(&root, &Snapshot::new(path, now), &request.content)?;
        Ok(true)
    }
}
