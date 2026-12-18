use super::Data;

const FONT_SIZE: &str = "baseFontSize";
const ACCENT_COLOR: &str = "accentColor";
const TEXT_FONT: &str = "textFontFamily";
const MONOSPACE_FONT: &str = "monospaceFontFamily";
const INTERFACE_FONT: &str = "interfaceFontFamily";
const SNIPPETS: &str = "enabledCssSnippets";
const DEFAULT_FONT_SIZE: u32 = 16;
const FONT_SIZES: std::ops::RangeInclusive<u32> = 10..=30;

/// Obsidian's `.obsidian/appearance.json`: font size, accent colour, fonts and the CSS snippets
/// of `.obsidian/snippets` that are turned on. Empty fonts and no accent mean the app's own.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Appearance {
    font_size: u32,
    accent_color: Option<String>,
    text_font: String,
    monospace_font: String,
    interface_font: String,
    enabled_snippets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidAppearanceError {
    #[error("font size {0} is outside 10 to 30")]
    FontSize(u32),
    #[error("`{0}` is not a colour like #2f8f6a")]
    AccentColor(String),
    #[error("`{0}` is not a snippet name")]
    SnippetName(String),
}

impl Appearance {
    pub fn new(
        font_size: u32,
        accent_color: &str,
        fonts: [&str; 3],
        enabled_snippets: Vec<String>,
    ) -> Result<Self, InvalidAppearanceError> {
        if !FONT_SIZES.contains(&font_size) {
            return Err(InvalidAppearanceError::FontSize(font_size));
        }
        let accent = accent_color.trim();
        let accent_color = match accent {
            "" => None,
            color if is_colour(color) => Some(color.to_ascii_lowercase()),
            color => return Err(InvalidAppearanceError::AccentColor(color.to_string())),
        };
        if let Some(name) = enabled_snippets.iter().find(|name| !is_snippet_name(name)) {
            return Err(InvalidAppearanceError::SnippetName(name.clone()));
        }
        let [text_font, monospace_font, interface_font] = fonts.map(|font| font.trim().to_string());
        Ok(Self {
            font_size,
            accent_color,
            text_font,
            monospace_font,
            interface_font,
            enabled_snippets,
        })
    }

    /// The settings as Obsidian wrote them; values Jade cannot use fall back to the defaults.
    pub fn from_settings(settings: &Data) -> Self {
        let font_size = settings
            .get(FONT_SIZE)
            .and_then(Data::as_number)
            .map(|size| size.round() as u32)
            .filter(|size| FONT_SIZES.contains(size))
            .unwrap_or(DEFAULT_FONT_SIZE);
        let text = |key: &str| {
            settings
                .get(key)
                .and_then(Data::as_text)
                .map(|value| value.trim().to_string())
                .unwrap_or_default()
        };
        let accent = text(ACCENT_COLOR);
        Self {
            font_size,
            accent_color: is_colour(&accent).then(|| accent.to_ascii_lowercase()),
            text_font: text(TEXT_FONT),
            monospace_font: text(MONOSPACE_FONT),
            interface_font: text(INTERFACE_FONT),
            enabled_snippets: settings
                .get(SNIPPETS)
                .and_then(Data::as_list)
                .unwrap_or_default()
                .iter()
                .filter_map(Data::as_text)
                .filter(|name| is_snippet_name(name))
                .map(str::to_string)
                .collect(),
        }
    }

    pub fn font_size(&self) -> u32 {
        self.font_size
    }

    pub fn accent_color(&self) -> Option<&str> {
        self.accent_color.as_deref()
    }

    pub fn text_font(&self) -> &str {
        &self.text_font
    }

    pub fn monospace_font(&self) -> &str {
        &self.monospace_font
    }

    pub fn interface_font(&self) -> &str {
        &self.interface_font
    }

    pub fn enabled_snippets(&self) -> &[String] {
        &self.enabled_snippets
    }

    pub fn to_settings(&self) -> Vec<(&'static str, Data)> {
        vec![
            (FONT_SIZE, Data::Number(f64::from(self.font_size))),
            (
                ACCENT_COLOR,
                Data::Text(self.accent_color.clone().unwrap_or_default()),
            ),
            (TEXT_FONT, Data::Text(self.text_font.clone())),
            (MONOSPACE_FONT, Data::Text(self.monospace_font.clone())),
            (INTERFACE_FONT, Data::Text(self.interface_font.clone())),
            (
                SNIPPETS,
                Data::List(
                    self.enabled_snippets
                        .iter()
                        .map(|name| Data::Text(name.clone()))
                        .collect(),
                ),
            ),
        ]
    }
}

/// A snippet is `.obsidian/snippets/<name>.css`: a plain file name without the extension.
pub fn is_snippet_name(name: &str) -> bool {
    !name.trim().is_empty() && !name.starts_with('.') && !name.contains(['/', '\\'])
}

fn is_colour(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| {
        matches!(hex.len(), 3 | 6) && hex.chars().all(|digit| digit.is_ascii_hexdigit())
    })
}
