use super::error::NotesError;
use crate::domain::model::EntryKind;
use crate::domain::port::{DataFormat, NoteRepository, NoteRepositoryError};
use crate::domain::service::{JsonWriter, LinkWriter};
use crate::domain::value_object::{Data, ExcludedFiles, FilesAndLinks, VaultPath, VaultRoot};

pub(crate) const APP_SETTINGS: &str = ".obsidian/app.json";
pub(crate) const COMMAND_PALETTE_SETTINGS: &str = ".obsidian/command-palette.json";
pub(crate) const APPEARANCE_SETTINGS: &str = ".obsidian/appearance.json";

pub(crate) fn read(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
    file: &str,
) -> Data {
    VaultPath::parse(file)
        .ok()
        .and_then(|path| repository.read_text(root, &path).ok())
        .and_then(|text| format.parse(&text).ok())
        .unwrap_or(Data::Null)
}

pub(crate) fn excluded_files(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
) -> ExcludedFiles {
    FilesAndLinks::from_settings(&read(repository, format, root, APP_SETTINGS)).excluded_files()
}

pub(crate) const HOTKEY_SETTINGS: &str = ".obsidian/hotkeys.json";

pub(crate) fn change(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
    file: &str,
    key: &str,
    value: Data,
) -> Result<(), NotesError> {
    change_all(repository, format, root, file, vec![(key, value)])
}

pub(crate) fn change_all(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
    file: &str,
    values: Vec<(&str, Data)>,
) -> Result<(), NotesError> {
    rewrite(repository, format, root, file, |settings| {
        for (key, value) in values {
            match settings.iter_mut().find(|(name, _)| name == key) {
                Some((_, existing)) => *existing = value,
                None => settings.push((key.to_string(), value)),
            }
        }
    })
}

pub(crate) fn remove(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
    file: &str,
    key: &str,
) -> Result<(), NotesError> {
    rewrite(repository, format, root, file, |settings| {
        settings.retain(|(name, _)| name != key);
    })
}

fn rewrite(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
    file: &str,
    edit: impl FnOnce(&mut Vec<(String, Data)>),
) -> Result<(), NotesError> {
    let path = VaultPath::parse(file)?;
    let mut settings = match repository.read_text(root, &path) {
        Ok(text) => match format.parse(&text) {
            Ok(Data::Map(entries)) => entries,
            Ok(Data::Null) => Vec::new(),
            _ => return Err(NotesError::InvalidSettings(file.to_string())),
        },
        Err(NoteRepositoryError::NotFound(_)) => Vec::new(),
        Err(error) => return Err(error.into()),
    };
    edit(&mut settings);
    let json = JsonWriter.write(&Data::Map(settings));
    Ok(repository.write_bytes(root, &path, json.as_bytes())?)
}

pub(crate) fn new_note_folder(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
    from: Option<&str>,
) -> Option<VaultPath> {
    let settings = read(repository, format, root, APP_SETTINGS);
    let from = from.and_then(|path| VaultPath::parse(path).ok());
    FilesAndLinks::from_settings(&settings)
        .new_file_location()
        .folder_for(from.as_ref())
}

pub(crate) fn link_writer(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
) -> Result<LinkWriter, NotesError> {
    let settings = FilesAndLinks::from_settings(&read(repository, format, root, APP_SETTINGS));
    let files: Vec<VaultPath> = repository
        .list(root)?
        .into_iter()
        .filter(|entry| entry.kind != EntryKind::Folder)
        .map(|entry| entry.path)
        .collect();
    Ok(LinkWriter::new(
        settings.link_format(),
        settings.markdown_links(),
        &files,
    ))
}
