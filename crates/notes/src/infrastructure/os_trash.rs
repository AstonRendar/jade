use crate::domain::port::{SystemTrash, SystemTrashError};
use crate::domain::value_object::{VaultPath, VaultRoot};

/// The desktop's trash (Finder, freedesktop.org, Recycle Bin); mobile systems have none.
#[derive(Debug, Clone, Copy, Default)]
pub struct OsTrash;

impl SystemTrash for OsTrash {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn discard(&self, root: &VaultRoot, path: &VaultPath) -> Result<(), SystemTrashError> {
        trash::delete(root.as_path().join(path.as_str()))
            .map_err(|error| SystemTrashError(error.to_string()))
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn discard(&self, _root: &VaultRoot, _path: &VaultPath) -> Result<(), SystemTrashError> {
        Err(SystemTrashError("mobile systems have no trash".to_string()))
    }
}
