/// Obsidian's `propertiesInDocument`: how a note's properties are shown above its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropertiesDisplay {
    Visible,
    Hidden,
    Source,
}

impl PropertiesDisplay {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "visible" => Some(Self::Visible),
            "hidden" => Some(Self::Hidden),
            "source" => Some(Self::Source),
            _ => None,
        }
    }

    pub fn from_setting(setting: Option<&str>) -> Self {
        setting.and_then(Self::from_name).unwrap_or(Self::Visible)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Visible => "visible",
            Self::Hidden => "hidden",
            Self::Source => "source",
        }
    }
}
