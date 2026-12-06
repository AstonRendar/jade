use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::service::TemplateRenderer;
use crate::domain::value_object::{Data, VaultPath, VaultRoot};

const SETTINGS_FILE: &str = ".obsidian/templates.json";

pub(crate) struct TemplatesSettings(Data);

impl TemplatesSettings {
    pub(crate) fn read(
        repository: &impl NoteRepository,
        format: &impl DataFormat,
        root: &VaultRoot,
    ) -> Self {
        Self(
            VaultPath::parse(SETTINGS_FILE)
                .ok()
                .and_then(|path| repository.read_text(root, &path).ok())
                .and_then(|text| format.parse(&text).ok())
                .unwrap_or(Data::Null),
        )
    }

    pub(crate) fn folder(&self) -> Option<VaultPath> {
        self.text("folder")
            .map(|folder| folder.trim().trim_matches('/'))
            .filter(|folder| !folder.is_empty())
            .and_then(|folder| VaultPath::parse(folder).ok())
    }

    pub(crate) fn renderer(&self) -> TemplateRenderer {
        TemplateRenderer::new(self.text("dateFormat"), self.text("timeFormat"))
    }

    fn text(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(Data::as_text)
    }
}
