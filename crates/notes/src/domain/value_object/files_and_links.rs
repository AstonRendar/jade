use super::{Data, ExcludedFiles, VaultPath};

const NEW_FILE_LOCATION: &str = "newFileLocation";
const NEW_FILE_FOLDER: &str = "newFileFolderPath";
const LINK_FORMAT: &str = "newLinkFormat";
const MARKDOWN_LINKS: &str = "useMarkdownLinks";
const ATTACHMENT_FOLDER: &str = "attachmentFolderPath";
const EXCLUDED: &str = "userIgnoreFilters";
const TRASH: &str = "trashOption";
const VAULT_ROOT: &str = "/";

/// Obsidian's "Files and links" options in `.obsidian/app.json`, with its defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesAndLinks {
    new_file_location: NewFileLocation,
    link_format: LinkFormat,
    markdown_links: bool,
    attachment_folder: String,
    excluded: Vec<String>,
    trash: TrashOption,
}

/// Where new notes go: Obsidian's `newFileLocation` and `newFileFolderPath`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NewFileLocation {
    Root,
    CurrentFolder,
    Folder(VaultPath),
}

/// How links Jade writes point at their target: Obsidian's `newLinkFormat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkFormat {
    Shortest,
    Relative,
    Absolute,
}

/// Where deleted files go: Obsidian's `trashOption`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrashOption {
    System,
    Local,
    None,
}

impl FilesAndLinks {
    pub fn new(
        new_file_location: NewFileLocation,
        link_format: LinkFormat,
        markdown_links: bool,
        attachment_folder: String,
        excluded: Vec<String>,
        trash: TrashOption,
    ) -> Self {
        Self {
            new_file_location,
            link_format,
            markdown_links,
            attachment_folder,
            excluded,
            trash,
        }
    }

    pub fn from_settings(settings: &Data) -> Self {
        let text = |key| settings.get(key).and_then(Data::as_text);
        Self {
            new_file_location: NewFileLocation::parse(
                text(NEW_FILE_LOCATION).unwrap_or_default(),
                text(NEW_FILE_FOLDER).unwrap_or_default(),
            )
            .unwrap_or(NewFileLocation::Root),
            link_format: text(LINK_FORMAT)
                .and_then(LinkFormat::from_key)
                .unwrap_or(LinkFormat::Shortest),
            markdown_links: matches!(settings.get(MARKDOWN_LINKS), Some(Data::Boolean(true))),
            attachment_folder: text(ATTACHMENT_FOLDER).unwrap_or(VAULT_ROOT).to_string(),
            excluded: settings
                .get(EXCLUDED)
                .and_then(Data::as_list)
                .unwrap_or_default()
                .iter()
                .filter_map(Data::as_text)
                .map(str::to_string)
                .collect(),
            trash: text(TRASH)
                .and_then(TrashOption::from_key)
                .unwrap_or(TrashOption::System),
        }
    }

    pub fn to_settings(&self) -> Vec<(&'static str, Data)> {
        let mut settings = vec![(
            NEW_FILE_LOCATION,
            Data::Text(self.new_file_location.key().to_string()),
        )];
        if let NewFileLocation::Folder(folder) = &self.new_file_location {
            settings.push((NEW_FILE_FOLDER, Data::Text(folder.as_str().to_string())));
        }
        settings.extend([
            (LINK_FORMAT, Data::Text(self.link_format.key().to_string())),
            (MARKDOWN_LINKS, Data::Boolean(self.markdown_links)),
            (
                ATTACHMENT_FOLDER,
                Data::Text(self.attachment_folder.clone()),
            ),
            (
                EXCLUDED,
                Data::List(self.excluded.iter().cloned().map(Data::Text).collect()),
            ),
            (TRASH, Data::Text(self.trash.key().to_string())),
        ]);
        settings
    }

    pub fn new_file_location(&self) -> &NewFileLocation {
        &self.new_file_location
    }

    pub fn link_format(&self) -> LinkFormat {
        self.link_format
    }

    pub fn markdown_links(&self) -> bool {
        self.markdown_links
    }

    pub fn attachment_folder(&self) -> &str {
        &self.attachment_folder
    }

    pub fn excluded(&self) -> &[String] {
        &self.excluded
    }

    pub fn excluded_files(&self) -> ExcludedFiles {
        ExcludedFiles::new(&self.excluded)
    }

    pub fn trash(&self) -> TrashOption {
        self.trash
    }
}

impl NewFileLocation {
    /// `None` for a location Obsidian does not have; a missing or invalid folder means the root.
    pub fn parse(location: &str, folder: &str) -> Option<Self> {
        match location {
            "" | "root" => Some(Self::Root),
            "current" => Some(Self::CurrentFolder),
            "folder" => {
                Some(VaultPath::parse(folder.trim_matches('/')).map_or(Self::Root, Self::Folder))
            }
            _ => None,
        }
    }

    pub fn folder_for(&self, current_note: Option<&VaultPath>) -> Option<VaultPath> {
        match self {
            Self::Root => None,
            Self::CurrentFolder => current_note.and_then(VaultPath::parent),
            Self::Folder(folder) => Some(folder.clone()),
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::CurrentFolder => "current",
            Self::Folder(_) => "folder",
        }
    }
}

impl LinkFormat {
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "shortest" => Some(Self::Shortest),
            "relative" => Some(Self::Relative),
            "absolute" => Some(Self::Absolute),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Shortest => "shortest",
            Self::Relative => "relative",
            Self::Absolute => "absolute",
        }
    }
}

impl TrashOption {
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "system" => Some(Self::System),
            "local" => Some(Self::Local),
            "none" => Some(Self::None),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Local => "local",
            Self::None => "none",
        }
    }
}
