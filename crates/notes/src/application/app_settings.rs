use super::error::NotesError;
use crate::domain::port::{DataFormat, NoteRepository, NoteRepositoryError};
use crate::domain::service::JsonWriter;
use crate::domain::value_object::{Data, VaultPath, VaultRoot};

pub(crate) const SETTINGS_FILE: &str = ".obsidian/app.json";

pub(crate) fn read(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
) -> Data {
    VaultPath::parse(SETTINGS_FILE)
        .ok()
        .and_then(|path| repository.read_text(root, &path).ok())
        .and_then(|text| format.parse(&text).ok())
        .unwrap_or(Data::Null)
}

pub(crate) fn change(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
    key: &str,
    value: Data,
) -> Result<(), NotesError> {
    let path = VaultPath::parse(SETTINGS_FILE)?;
    let mut settings = match repository.read_text(root, &path) {
        Ok(text) => match format.parse(&text) {
            Ok(Data::Map(entries)) => entries,
            Ok(Data::Null) => Vec::new(),
            _ => return Err(NotesError::InvalidSettings(SETTINGS_FILE.to_string())),
        },
        Err(NoteRepositoryError::NotFound(_)) => Vec::new(),
        Err(error) => return Err(error.into()),
    };
    match settings.iter_mut().find(|(name, _)| name == key) {
        Some((_, existing)) => *existing = value,
        None => settings.push((key.to_string(), value)),
    }
    let json = JsonWriter.write(&Data::Map(settings));
    Ok(repository.write_bytes(root, &path, json.as_bytes())?)
}
