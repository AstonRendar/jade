use super::error::NotesError;
use crate::domain::port::NoteRepository;
use crate::domain::value_object::{VaultPath, VaultRoot};

/// The first of `name`, `name 1`, `name 2`… (before the extension) not taken in `folder`.
pub(crate) fn available_path(
    repository: &impl NoteRepository,
    root: &VaultRoot,
    folder: Option<&VaultPath>,
    file_name: &str,
) -> Result<VaultPath, NotesError> {
    let (stem, extension) = match file_name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
        _ => (file_name, String::new()),
    };
    for attempt in 0.. {
        let name = if attempt == 0 {
            file_name.to_string()
        } else {
            format!("{stem} {attempt}{extension}")
        };
        let path = match folder {
            Some(folder) => folder.join(&name)?,
            None => VaultPath::parse(&name)?,
        };
        if !repository.entry_exists(root, &path)? {
            return Ok(path);
        }
    }
    Err(NotesError::AlreadyExists(VaultPath::parse(file_name)?))
}
