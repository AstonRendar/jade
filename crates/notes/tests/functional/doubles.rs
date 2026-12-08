use jade_notes::domain::port::{Clock, SystemTrash, SystemTrashError};
use jade_notes::domain::value_object::{VaultPath, VaultRoot};

pub const NOW: i64 = 1_796_571_000_000;

pub struct FixedClock(pub i64);

impl Clock for FixedClock {
    fn now(&self) -> i64 {
        self.0
    }
}

pub struct NoSystemTrash;

impl SystemTrash for NoSystemTrash {
    fn discard(&self, _root: &VaultRoot, _path: &VaultPath) -> Result<(), SystemTrashError> {
        Err(SystemTrashError("no system trash in tests".to_string()))
    }
}
