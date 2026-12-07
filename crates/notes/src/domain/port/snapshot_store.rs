use crate::domain::model::Snapshot;
use crate::domain::value_object::{NotePath, VaultRoot};

/// Local copies of notes kept outside the vault, per device.
pub trait SnapshotStore {
    fn list(&self, root: &VaultRoot) -> Result<Vec<Snapshot>, SnapshotStoreError>;
    fn list_of(
        &self,
        root: &VaultRoot,
        path: &NotePath,
    ) -> Result<Vec<Snapshot>, SnapshotStoreError>;
    fn read(&self, root: &VaultRoot, snapshot: &Snapshot) -> Result<String, SnapshotStoreError>;
    fn save(
        &self,
        root: &VaultRoot,
        snapshot: &Snapshot,
        content: &str,
    ) -> Result<(), SnapshotStoreError>;
    fn delete(&self, root: &VaultRoot, snapshot: &Snapshot) -> Result<(), SnapshotStoreError>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SnapshotStoreError {
    #[error("snapshot not found")]
    NotFound,
    #[error("storage failure: {0}")]
    Io(String),
}
