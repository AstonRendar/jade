use jade_shared::application::use_case::UseCase;

use super::error::{vault_root, NotesError};
use super::obsidian_settings::{self, HOTKEY_SETTINGS};
use crate::domain::port::{DataFormat, NoteRepository};
use crate::domain::value_object::{Data, Hotkey};

pub struct ReadHotkeysRequest {
    pub vault_root: String,
}

/// The hotkeys the vault sets for one command; none means the command was unbound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandHotkeys {
    pub command: String,
    pub hotkeys: Vec<Hotkey>,
}

pub struct ReadHotkeys<R, F> {
    repository: R,
    format: F,
}

impl<R: NoteRepository, F: DataFormat> ReadHotkeys<R, F> {
    pub fn new(repository: R, format: F) -> Self {
        Self { repository, format }
    }
}

impl<R: NoteRepository, F: DataFormat> UseCase for ReadHotkeys<R, F> {
    type Request = ReadHotkeysRequest;
    type Response = Vec<CommandHotkeys>;
    type Error = NotesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let root = vault_root(&request.vault_root)?;
        let settings =
            obsidian_settings::read(&self.repository, &self.format, &root, HOTKEY_SETTINGS);
        let Data::Map(entries) = settings else {
            return Ok(Vec::new());
        };
        let mut commands: Vec<CommandHotkeys> = entries
            .iter()
            .filter_map(|(command, value)| {
                Some(CommandHotkeys {
                    command: command.clone(),
                    hotkeys: value.as_list()?.iter().filter_map(hotkey).collect(),
                })
            })
            .collect();
        commands.sort_by(|a, b| a.command.cmp(&b.command));
        Ok(commands)
    }
}

fn hotkey(value: &Data) -> Option<Hotkey> {
    let modifiers: Vec<&str> = value
        .get("modifiers")
        .and_then(Data::as_list)
        .unwrap_or_default()
        .iter()
        .filter_map(Data::as_text)
        .collect();
    Hotkey::parse(&modifiers, value.get("key")?.as_text()?).ok()
}
