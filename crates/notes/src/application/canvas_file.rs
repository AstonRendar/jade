use super::error::NotesError;
use crate::domain::model::Canvas;
use crate::domain::port::{DataFormat, NoteRepository, NoteRepositoryError};
use crate::domain::service::JsonWriter;
use crate::domain::value_object::{Data, VaultPath, VaultRoot};

pub(crate) const CANVAS_EXTENSION: &str = ".canvas";

pub(crate) fn canvas_path(path: &str) -> Result<VaultPath, NotesError> {
    if !path.to_lowercase().ends_with(CANVAS_EXTENSION) {
        return Err(NotesError::InvalidPath(path.to_string()));
    }
    Ok(VaultPath::parse(path)?)
}

pub(crate) fn load(
    repository: &impl NoteRepository,
    format: &impl DataFormat,
    root: &VaultRoot,
    path: &VaultPath,
    missing: Option<Data>,
) -> Result<Canvas, NotesError> {
    let data = match (repository.read_text(root, path), missing) {
        (Ok(text), _) if text.trim().is_empty() => Data::Null,
        (Ok(text), _) => format
            .parse(&text)
            .map_err(|error| NotesError::InvalidCanvas(error.0))?,
        (Err(NoteRepositoryError::NotFound(_)), Some(data)) => data,
        (Err(error), _) => return Err(error.into()),
    };
    Ok(Canvas::from_data(data)?)
}

pub(crate) fn save(
    repository: &impl NoteRepository,
    root: &VaultRoot,
    path: &VaultPath,
    canvas: &Canvas,
) -> Result<(), NotesError> {
    let json = JsonWriter.write(&canvas.to_data());
    Ok(repository.write_bytes(root, path, json.as_bytes())?)
}
