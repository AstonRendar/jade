use crate::domain::value_object::{VaultPath, VaultRoot};

/// The operating system's trash, where deleted files can be restored from.
pub trait SystemTrash {
    fn discard(&self, root: &VaultRoot, path: &VaultPath) -> Result<(), SystemTrashError>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("system trash unavailable: {0}")]
pub struct SystemTrashError(pub String);

impl<T: SystemTrash> SystemTrash for &T {
    fn discard(&self, root: &VaultRoot, path: &VaultPath) -> Result<(), SystemTrashError> {
        (**self).discard(root, path)
    }
}
