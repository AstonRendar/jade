use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, HOTKEY_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::{Data, Hotkey};

pub struct HotkeyRequest {
    pub modifiers: Vec<String>,
    pub key: String,
}

/// `hotkeys: None` drops the command from `.obsidian/hotkeys.json`, back to its default.
pub struct SetHotkeysRequest {
    pub vault_root: String,
    pub command: String,
    pub hotkeys: Option<Vec<HotkeyRequest>>,
}

pub struct SetHotkeys<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> SetHotkeys<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for SetHotkeys<R, F> {
    type Request = SetHotkeysRequest;
    type Response = ();
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        if request.command.trim().is_empty() {
            return Err(NotesError::InvalidSettings(request.command));
        }
        let root = vault_root(&request.vault_root)?;
        let Some(hotkeys) = request.hotkeys else {
            return obsidian_settings::remove(
                &self.repository,
                &self.format,
                &root,
                HOTKEY_SETTINGS,
                &request.command,
            );
        };
        let hotkeys = hotkeys
            .iter()
            .map(|hotkey| {
                let modifiers: Vec<&str> = hotkey.modifiers.iter().map(String::as_str).collect();
                Hotkey::parse(&modifiers, &hotkey.key)
            })
            .collect::<Result<Vec<_>, _>>()?;
        obsidian_settings::change(
            &self.repository,
            &self.format,
            &root,
            HOTKEY_SETTINGS,
            &request.command,
            Data::List(hotkeys.iter().map(as_data).collect()),
        )
    }
}

fn as_data(hotkey: &Hotkey) -> Data {
    Data::Map(vec![
        (
            "modifiers".to_string(),
            Data::List(
                hotkey
                    .modifiers()
                    .iter()
                    .map(|modifier| Data::Text(modifier.name().to_string()))
                    .collect(),
            ),
        ),
        ("key".to_string(), Data::Text(hotkey.key().to_string())),
    ])
}
