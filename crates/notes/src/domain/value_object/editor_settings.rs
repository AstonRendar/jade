use super::Data;

/// The editor options Obsidian keeps in `.obsidian/app.json`, with its defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EditorSettings {
    spellcheck: bool,
    vim_mode: bool,
}

/// One editor option, named as in `.obsidian/app.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EditorSetting {
    Spellcheck,
    VimMode,
}

impl EditorSettings {
    pub fn from_settings(settings: &Data) -> Self {
        Self {
            spellcheck: flag(settings, EditorSetting::Spellcheck).unwrap_or(true),
            vim_mode: flag(settings, EditorSetting::VimMode).unwrap_or(false),
        }
    }

    pub fn spellcheck(&self) -> bool {
        self.spellcheck
    }

    pub fn vim_mode(&self) -> bool {
        self.vim_mode
    }
}

impl EditorSetting {
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "spellcheck" => Some(Self::Spellcheck),
            "vimMode" => Some(Self::VimMode),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Spellcheck => "spellcheck",
            Self::VimMode => "vimMode",
        }
    }
}

fn flag(settings: &Data, setting: EditorSetting) -> Option<bool> {
    match settings.get(setting.key()) {
        Some(Data::Boolean(value)) => Some(*value),
        _ => None,
    }
}
