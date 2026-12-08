/// A key combination as Obsidian writes it in `.obsidian/hotkeys.json`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Hotkey {
    modifiers: Vec<Modifier>,
    key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Modifier {
    Mod,
    Ctrl,
    Meta,
    Shift,
    Alt,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid hotkey `{0}`")]
pub struct InvalidHotkeyError(pub String);

impl Hotkey {
    pub fn parse(modifiers: &[&str], key: &str) -> Result<Self, InvalidHotkeyError> {
        let invalid = || InvalidHotkeyError(format!("{}+{key}", modifiers.join("+")));
        let mut parsed = modifiers
            .iter()
            .map(|name| Modifier::from_name(name).ok_or_else(invalid))
            .collect::<Result<Vec<_>, _>>()?;
        if key.trim().is_empty() {
            return Err(invalid());
        }
        parsed.sort();
        parsed.dedup();
        Ok(Self {
            modifiers: parsed,
            key: key.to_string(),
        })
    }

    pub fn modifiers(&self) -> &[Modifier] {
        &self.modifiers
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

impl Modifier {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Mod" => Some(Self::Mod),
            "Ctrl" => Some(Self::Ctrl),
            "Meta" => Some(Self::Meta),
            "Shift" => Some(Self::Shift),
            "Alt" => Some(Self::Alt),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Mod => "Mod",
            Self::Ctrl => "Ctrl",
            Self::Meta => "Meta",
            Self::Shift => "Shift",
            Self::Alt => "Alt",
        }
    }
}
