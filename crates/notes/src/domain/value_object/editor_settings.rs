use super::Data;

/// The editor options Obsidian keeps in `.obsidian/app.json`, with its defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EditorSettings {
    spellcheck: bool,
    vim_mode: bool,
    live_preview: bool,
}

/// One editor option, named as in `.obsidian/app.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EditorSetting {
    Spellcheck,
    VimMode,
    LivePreview,
}

impl EditorSettings {
    pub fn from_settings(settings: &Data) -> Self {
        Self {
            spellcheck: flag(settings, EditorSetting::Spellcheck).unwrap_or(true),
            vim_mode: flag(settings, EditorSetting::VimMode).unwrap_or(false),
            live_preview: flag(settings, EditorSetting::LivePreview).unwrap_or(true),
        }
    }

    pub fn spellcheck(&self) -> bool {
        self.spellcheck
    }

    pub fn vim_mode(&self) -> bool {
        self.vim_mode
    }

    pub fn live_preview(&self) -> bool {
        self.live_preview
    }
}

impl EditorSetting {
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "spellcheck" => Some(Self::Spellcheck),
            "vimMode" => Some(Self::VimMode),
            "livePreview" => Some(Self::LivePreview),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Spellcheck => "spellcheck",
            Self::VimMode => "vimMode",
            Self::LivePreview => "livePreview",
        }
    }
}

fn flag(settings: &Data, setting: EditorSetting) -> Option<bool> {
    match settings.get(setting.key()) {
        Some(Data::Boolean(value)) => Some(*value),
        _ => None,
    }
}
