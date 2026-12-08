use crate::domain::value_object::NotePath;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Snapshot {
    path: NotePath,
    taken_at: i64,
}

impl Snapshot {
    pub fn new(path: NotePath, taken_at: i64) -> Self {
        Self { path, taken_at }
    }

    pub fn path(&self) -> &NotePath {
        &self.path
    }

    pub fn taken_at(&self) -> i64 {
        self.taken_at
    }
}
