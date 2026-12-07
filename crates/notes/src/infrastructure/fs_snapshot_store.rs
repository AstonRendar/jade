use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::domain::model::Snapshot;
use crate::domain::port::{SnapshotStore, SnapshotStoreError};
use crate::domain::value_object::{NotePath, VaultRoot};

const EXTENSION: &str = ".md";

/// Keeps each snapshot as `<base>/<encoded vault root>/<note path>/<taken at>.md`.
#[derive(Debug, Clone)]
pub struct FsSnapshotStore {
    base: PathBuf,
}

impl FsSnapshotStore {
    pub fn new(base: PathBuf) -> Self {
        Self { base }
    }

    fn vault_folder(&self, root: &VaultRoot) -> PathBuf {
        self.base.join(encoded(root.as_path()))
    }

    fn note_folder(&self, root: &VaultRoot, path: &NotePath) -> PathBuf {
        path.as_str()
            .split('/')
            .fold(self.vault_folder(root), |folder, part| folder.join(part))
    }

    fn file(&self, root: &VaultRoot, snapshot: &Snapshot) -> PathBuf {
        self.note_folder(root, snapshot.path())
            .join(format!("{}{EXTENSION}", snapshot.taken_at()))
    }
}

impl SnapshotStore for FsSnapshotStore {
    fn list(&self, root: &VaultRoot) -> Result<Vec<Snapshot>, SnapshotStoreError> {
        let mut snapshots = Vec::new();
        collect(&self.vault_folder(root), "", &mut snapshots).map_err(storage)?;
        Ok(snapshots)
    }

    fn list_of(
        &self,
        root: &VaultRoot,
        path: &NotePath,
    ) -> Result<Vec<Snapshot>, SnapshotStoreError> {
        let folder = self.note_folder(root, path);
        if !folder.is_dir() {
            return Ok(Vec::new());
        }
        let mut snapshots = Vec::new();
        for entry in fs::read_dir(folder).map_err(storage)? {
            let entry = entry.map_err(storage)?;
            if let Some(taken_at) = taken_at(&entry.path()) {
                snapshots.push(Snapshot::new(path.clone(), taken_at));
            }
        }
        Ok(snapshots)
    }

    fn read(&self, root: &VaultRoot, snapshot: &Snapshot) -> Result<String, SnapshotStoreError> {
        fs::read_to_string(self.file(root, snapshot)).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => SnapshotStoreError::NotFound,
            _ => storage(error),
        })
    }

    fn save(
        &self,
        root: &VaultRoot,
        snapshot: &Snapshot,
        content: &str,
    ) -> Result<(), SnapshotStoreError> {
        fs::create_dir_all(self.note_folder(root, snapshot.path())).map_err(storage)?;
        fs::write(self.file(root, snapshot), content).map_err(storage)
    }

    fn delete(&self, root: &VaultRoot, snapshot: &Snapshot) -> Result<(), SnapshotStoreError> {
        match fs::remove_file(self.file(root, snapshot)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(storage(error)),
            _ => Ok(()),
        }
    }
}

fn collect(folder: &Path, relative: &str, snapshots: &mut Vec<Snapshot>) -> io::Result<()> {
    if !folder.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let child = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            collect(&path, &child, snapshots)?;
        } else if let (Some(taken_at), Ok(note)) = (taken_at(&path), NotePath::parse(relative)) {
            snapshots.push(Snapshot::new(note, taken_at));
        }
    }
    Ok(())
}

fn taken_at(file: &Path) -> Option<i64> {
    file.file_name()?
        .to_str()?
        .strip_suffix(EXTENSION)?
        .parse()
        .ok()
}

fn encoded(root: &Path) -> String {
    root.to_string_lossy()
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' => (byte as char).to_string(),
            _ => format!("_{byte:02X}"),
        })
        .collect()
}

fn storage(error: io::Error) -> SnapshotStoreError {
    SnapshotStoreError::Io(error.to_string())
}
