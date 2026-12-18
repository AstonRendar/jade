use jade_notes::domain::model::{FileMetadata, Note, Snapshot, VaultEntry};
use jade_notes::domain::port::{
    DataFormat, DataFormatError, NoteRepository, NoteRepositoryError, SnapshotStore,
    SnapshotStoreError, SystemTrash, SystemTrashError,
};
use jade_notes::domain::value_object::{Data, NotePath, VaultPath, VaultRoot};
use mockall::mock;

mock! {
    pub NoteRepository {}

    impl NoteRepository for NoteRepository {
        fn vault_exists(&self, root: &VaultRoot) -> bool;
        fn create_root(&self, root: &VaultRoot) -> Result<(), NoteRepositoryError>;
        fn delete_root(&self, root: &VaultRoot) -> Result<(), NoteRepositoryError>;
        fn entry_exists(&self, root: &VaultRoot, path: &VaultPath) -> Result<bool, NoteRepositoryError>;
        fn list(&self, root: &VaultRoot) -> Result<Vec<VaultEntry>, NoteRepositoryError>;
        fn read(&self, root: &VaultRoot, path: &NotePath) -> Result<String, NoteRepositoryError>;
        fn write(&self, root: &VaultRoot, path: &NotePath, content: &str) -> Result<(), NoteRepositoryError>;
        fn create_folder(&self, root: &VaultRoot, path: &VaultPath) -> Result<(), NoteRepositoryError>;
        fn rename(&self, root: &VaultRoot, from: &VaultPath, to: &VaultPath) -> Result<(), NoteRepositoryError>;
        fn delete(&self, root: &VaultRoot, path: &VaultPath) -> Result<(), NoteRepositoryError>;
        fn notes(&self, root: &VaultRoot) -> Result<Vec<Note>, NoteRepositoryError>;
        fn read_text(&self, root: &VaultRoot, path: &VaultPath) -> Result<String, NoteRepositoryError>;
        fn write_bytes(&self, root: &VaultRoot, path: &VaultPath, content: &[u8]) -> Result<(), NoteRepositoryError>;
        fn metadata(&self, root: &VaultRoot, path: &VaultPath) -> Result<FileMetadata, NoteRepositoryError>;
        fn list_files(&self, root: &VaultRoot, folder: &VaultPath) -> Result<Vec<String>, NoteRepositoryError>;
    }
}

mock! {
    pub DataFormat {}

    impl DataFormat for DataFormat {
        fn parse(&self, text: &str) -> Result<Data, DataFormatError>;
    }
}

mock! {
    pub SystemTrash {}

    impl SystemTrash for SystemTrash {
        fn discard(&self, root: &VaultRoot, path: &VaultPath) -> Result<(), SystemTrashError>;
    }
}

mock! {
    pub SnapshotStore {}

    impl SnapshotStore for SnapshotStore {
        fn list(&self, root: &VaultRoot) -> Result<Vec<Snapshot>, SnapshotStoreError>;
        fn list_of(&self, root: &VaultRoot, path: &NotePath) -> Result<Vec<Snapshot>, SnapshotStoreError>;
        fn read(&self, root: &VaultRoot, snapshot: &Snapshot) -> Result<String, SnapshotStoreError>;
        fn save(&self, root: &VaultRoot, snapshot: &Snapshot, content: &str) -> Result<(), SnapshotStoreError>;
        fn delete(&self, root: &VaultRoot, snapshot: &Snapshot) -> Result<(), SnapshotStoreError>;
    }
}

pub const NOW: i64 = 1_796_571_000_000;

pub struct FixedClock(pub i64);

impl jade_notes::domain::port::Clock for FixedClock {
    fn now(&self) -> i64 {
        self.0
    }
}
