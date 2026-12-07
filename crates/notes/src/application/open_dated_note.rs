use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::TemplateRenderer;
use crate::domain::value_object::{
    CalendarDate, Data, MomentFormat, NotePath, VaultPath, VaultRoot,
};

const NOTE_EXTENSION: &str = ".md";

pub struct DatedNoteKind {
    settings_file: &'static str,
    default_format: &'static str,
}

pub const DAILY_NOTE: DatedNoteKind = DatedNoteKind {
    settings_file: ".obsidian/daily-notes.json",
    default_format: "YYYY-MM-DD",
};

pub const UNIQUE_NOTE: DatedNoteKind = DatedNoteKind {
    settings_file: ".obsidian/zk-prefixer.json",
    default_format: "YYYYMMDDHHmm",
};

pub struct OpenDatedNoteRequest {
    pub vault_root: String,
    pub date: String,
    pub time: (u32, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedNote {
    pub path: NotePath,
    pub created: bool,
}

pub struct OpenDatedNote<R, F> {
    repository: R,
    format: F,
    kind: DatedNoteKind,
}

impl<R: NoteRepository, F: DataFormat> OpenDatedNote<R, F> {
    pub fn new(repository: R, format: F, kind: DatedNoteKind) -> Self {
        Self {
            repository,
            format,
            kind,
        }
    }

    fn settings(&self, root: &VaultRoot) -> Data {
        VaultPath::parse(self.kind.settings_file)
            .ok()
            .and_then(|path| self.repository.read_text(root, &path).ok())
            .and_then(|text| self.format.parse(&text).ok())
            .unwrap_or(Data::Null)
    }

    fn template(&self, root: &VaultRoot, settings: &Data) -> String {
        settings
            .get("template")
            .and_then(Data::as_text)
            .map(|path| path.trim().trim_end_matches(NOTE_EXTENSION))
            .filter(|path| !path.is_empty())
            .and_then(|path| VaultPath::parse(&format!("{path}{NOTE_EXTENSION}")).ok())
            .and_then(|path| self.repository.read_text(root, &path).ok())
            .unwrap_or_default()
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for OpenDatedNote<R, F> {
    type Request = OpenDatedNoteRequest;
    type Response = DatedNote;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let date =
            CalendarDate::parse(&request.date).map_err(|error| NotesError::InvalidDate(error.0))?;
        let settings = self.settings(&root);
        let pattern = settings
            .get("format")
            .and_then(Data::as_text)
            .filter(|pattern| !pattern.trim().is_empty())
            .unwrap_or(self.kind.default_format);
        let title = MomentFormat::new(Some(pattern)).format(date, request.time);
        let folder = settings
            .get("folder")
            .and_then(Data::as_text)
            .map(|folder| folder.trim().trim_matches('/'))
            .filter(|folder| !folder.is_empty());
        let path = NotePath::parse(&match folder {
            Some(folder) => format!("{folder}/{title}{NOTE_EXTENSION}"),
            None => format!("{title}{NOTE_EXTENSION}"),
        })?;
        if self.repository.entry_exists(&root, path.as_vault_path())? {
            return Ok(DatedNote {
                path,
                created: false,
            });
        }
        let name = title.rsplit('/').next().unwrap_or(&title);
        let content = TemplateRenderer::default().render(
            &self.template(&root, &settings),
            name,
            date,
            request.time,
        );
        self.repository.write(&root, &path, &content)?;
        Ok(DatedNote {
            path,
            created: true,
        })
    }
}
