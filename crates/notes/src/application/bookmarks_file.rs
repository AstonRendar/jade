use super::error::NotesError;
use crate::domain::model::Bookmarks;
use crate::domain::port::{DataFormat, NoteRepository, NoteRepositoryError};
use crate::domain::service::JsonWriter;
use crate::domain::value_object::{Data, VaultPath, VaultRoot};

const BOOKMARKS_FILE: &str = ".obsidian/bookmarks.json";

pub(crate) fn load(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
) -> Result<Bookmarks, NotesError> {
    let path = VaultPath::parse(BOOKMARKS_FILE)?;
    let data = match repository.read_text(root, &path) {
        Ok(text) => format
            .parse(&text)
            .map_err(|_| NotesError::InvalidBookmarks(BOOKMARKS_FILE.to_string()))?,
        Err(NoteRepositoryError::NotFound(_)) => Data::Null,
        Err(error) => return Err(error.into()),
    };
    Ok(Bookmarks::from_data(data)?)
}

pub(crate) fn save(
    repository: &impl NoteRepository,
    root: &VaultRoot,
    bookmarks: &Bookmarks,
) -> Result<(), NotesError> {
    let path = VaultPath::parse(BOOKMARKS_FILE)?;
    let json = JsonWriter.write(&bookmarks.to_data());
    Ok(repository.write_bytes(root, &path, json.as_bytes())?)
}
