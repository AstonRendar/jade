use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::model::{
    Base, BaseDocument, BaseTable, EntryKind, FileRecord, InvalidBaseError, VaultEntry,
    ViewSettings,
};
use crate::domain::port::{Clock, DataFormat, NoteRepository};
use crate::domain::service::{BaseQuery, FileCatalog, Frontmatter};
use crate::domain::value_object::{VaultPath, VaultRoot};

const BASE_EXTENSION: &str = ".base";

pub enum BaseSource {
    File(String),
    Block(String),
}

/// `this` is the file the base is shown in: the `.base` file itself or the note embedding it.
pub struct QueryBaseRequest {
    pub vault_root: String,
    pub source: BaseSource,
    pub this: String,
    pub view: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewSummary {
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryBaseResponse {
    pub views: Vec<ViewSummary>,
    pub view: usize,
    pub settings: ViewSettings,
    pub table: BaseTable,
}

pub struct QueryBase<R, F, C> {
    repository: R,
    format: F,
    clock: C,
}

impl<R: NoteRepository, F: DataFormat, C: Clock> QueryBase<R, F, C> {
    pub fn new(repository: R, format: F, clock: C) -> Self {
        Self {
            repository,
            format,
            clock,
        }
    }

    fn text(&self, root: &VaultRoot, source: BaseSource) -> Result<String, NotesError> {
        match source {
            BaseSource::Block(code) => Ok(code),
            BaseSource::File(path) => {
                let base = VaultPath::parse(&path)?;
                if !base.file_name().to_lowercase().ends_with(BASE_EXTENSION) {
                    return Err(NotesError::InvalidPath(path));
                }
                Ok(self.repository.read_text(root, &base)?)
            }
        }
    }

    fn records(&self, root: &VaultRoot) -> Result<Vec<FileRecord>, NotesError> {
        self.repository
            .list(root)?
            .into_iter()
            .filter(|entry| entry.kind != EntryKind::Folder)
            .map(|entry| self.record(root, entry))
            .collect()
    }

    fn record(&self, root: &VaultRoot, entry: VaultEntry) -> Result<FileRecord, NotesError> {
        let metadata = self.repository.metadata(root, &entry.path)?;
        if entry.kind != EntryKind::Note {
            return Ok(FileCatalog.file(entry.path, metadata));
        }
        let content = self.repository.read_text(root, &entry.path)?;
        let properties = Frontmatter::split(&content)
            .yaml
            .and_then(|yaml| self.format.parse(yaml).ok());
        Ok(FileCatalog.note(entry.path, metadata, properties.as_ref(), &content))
    }
}

impl<R: NoteRepository, F: DataFormat, C: Clock> UseCase for QueryBase<R, F, C> {
    type Request = QueryBaseRequest;
    type Response = QueryBaseResponse;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let host = VaultPath::parse(&request.this)?;
        let text = self.text(&root, request.source)?;
        let data = self
            .format
            .parse(&text)
            .map_err(|error| NotesError::InvalidBase(error.0))?;
        let invalid = |error: InvalidBaseError| NotesError::InvalidBase(error.to_string());
        let base = Base::from_data(&data).map_err(invalid)?;
        let index = request
            .view
            .and_then(|name| base.views.iter().position(|view| view.name == name))
            .unwrap_or(0);
        let records = self.records(&root)?;
        let this = records
            .iter()
            .find(|record| *record.path() == host)
            .cloned()
            .ok_or(NotesError::NotFound(host))?;
        let table = BaseQuery.run(&base, &base.views[index], &records, &this, self.clock.now());
        Ok(QueryBaseResponse {
            views: base
                .views
                .iter()
                .map(|view| ViewSummary {
                    name: view.name.clone(),
                    kind: view.kind.clone(),
                })
                .collect(),
            view: index,
            settings: BaseDocument::from_data(data)
                .map_err(invalid)?
                .settings(index)
                .ok_or_else(|| NotesError::InvalidBase(format!("views[{index}]")))?,
            table,
        })
    }
}
