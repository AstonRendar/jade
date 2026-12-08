use super::FileResolver;
use crate::domain::value_object::{relative_path, LinkFormat, VaultPath};

const NOTE_EXTENSION: &str = ".md";

/// Writes new links the way Obsidian's "Files and links" settings ask for.
#[derive(Debug, Clone)]
pub struct LinkWriter {
    format: LinkFormat,
    markdown: bool,
    resolver: FileResolver,
}

impl LinkWriter {
    pub fn new(format: LinkFormat, markdown: bool, files: &[VaultPath]) -> Self {
        Self {
            format,
            markdown,
            resolver: FileResolver::new(files),
        }
    }

    /// A link from the note at `source` to `target`; `text` is shown instead of the target
    /// when it differs from it.
    pub fn write(
        &self,
        source: &VaultPath,
        target: &VaultPath,
        text: Option<&str>,
        embed: bool,
    ) -> String {
        let bang = if embed { "!" } else { "" };
        let path = self.path(source, target);
        if self.markdown {
            let text = text.unwrap_or(if embed { "" } else { title(target) });
            return format!("{bang}[{text}]({})", percent_encoded(&path));
        }
        let path = without_note_extension(&path);
        match text {
            Some(text) if text != path => format!("{bang}[[{path}|{text}]]"),
            _ => format!("{bang}[[{path}]]"),
        }
    }

    fn path(&self, source: &VaultPath, target: &VaultPath) -> String {
        match self.format {
            LinkFormat::Absolute => target.as_str().to_string(),
            LinkFormat::Relative => relative_path(source, target.as_str()),
            LinkFormat::Shortest => {
                let name = target.file_name();
                if self.resolver.resolve(name).as_ref() == Some(target) {
                    name.to_string()
                } else {
                    target.as_str().to_string()
                }
            }
        }
    }
}

fn title(target: &VaultPath) -> &str {
    without_note_extension(target.file_name())
}

fn without_note_extension(path: &str) -> &str {
    let cut = path.len().saturating_sub(NOTE_EXTENSION.len());
    match path.get(cut..) {
        Some(extension) if extension.eq_ignore_ascii_case(NOTE_EXTENSION) => &path[..cut],
        _ => path,
    }
}

pub(crate) fn percent_encoded(path: &str) -> String {
    path.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"/._-~".contains(&byte) {
                (byte as char).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}
