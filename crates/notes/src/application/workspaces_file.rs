use super::error::NotesError;
use crate::domain::model::Workspaces;
use crate::domain::port::{DataFormat, NoteRepository, NoteRepositoryError};
use crate::domain::service::JsonWriter;
use crate::domain::value_object::{Data, VaultPath, VaultRoot};

const WORKSPACES_FILE: &str = ".obsidian/workspaces.json";

pub(crate) fn load(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
) -> Result<Workspaces, NotesError> {
    let path = VaultPath::parse(WORKSPACES_FILE)?;
    let data = match repository.read_text(root, &path) {
        Ok(text) => format
            .parse(&text)
            .map_err(|_| NotesError::InvalidSettings(WORKSPACES_FILE.to_string()))?,
        Err(NoteRepositoryError::NotFound(_)) => Data::Null,
        Err(error) => return Err(error.into()),
    };
    Ok(Workspaces::from_data(data)?)
}

pub(crate) fn save(
    repository: &impl NoteRepository,
    root: &VaultRoot,
    workspaces: &Workspaces,
) -> Result<(), NotesError> {
    let path = VaultPath::parse(WORKSPACES_FILE)?;
    let json = JsonWriter.write(&workspaces.to_data());
    Ok(repository.write_bytes(root, &path, json.as_bytes())?)
}
