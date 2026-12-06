use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::TemplateRenderer;
use crate::domain::value_object::{
    CalendarDate, Data, MomentFormat, NotePath, VaultPath, VaultRoot,
};

const SETTINGS_FILE: &str = ".obsidian/daily-notes.json";
const NOTE_EXTENSION: &str = ".md";

pub struct OpenDailyNoteRequest {
    pub vault_root: String,
    pub date: String,
    pub time: (u32, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyNote {
    pub path: NotePath,
    pub created: bool,
}

pub struct OpenDailyNote<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> OpenDailyNote<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }

    fn settings(&self, root: &VaultRoot) -> Data {
        VaultPath::parse(SETTINGS_FILE)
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

impl<R: NoteRepository, F: DataFormat> UseCase for OpenDailyNote<R, F> {
    type Request = OpenDailyNoteRequest;
    type Response = DailyNote;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let date =
            CalendarDate::parse(&request.date).map_err(|error| NotesError::InvalidDate(error.0))?;
        let settings = self.settings(&root);
        let title = MomentFormat::new(settings.get("format").and_then(Data::as_text))
            .format(date, request.time);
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
            return Ok(DailyNote {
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
        Ok(DailyNote {
            path,
            created: true,
        })
    }
}
