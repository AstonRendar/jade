use crate::domain::value_object::Data;

const ITEMS: &str = "items";

#[derive(Debug, Clone, PartialEq)]
pub struct Bookmark {
    pub kind: String,
    pub title: Option<String>,
    pub path: Option<String>,
    pub subpath: Option<String>,
    pub query: Option<String>,
    pub items: Vec<Bookmark>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewBookmark {
    File {
        path: String,
        subpath: Option<String>,
    },
    Folder {
        path: String,
    },
    Search {
        query: String,
    },
    Group {
        title: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidBookmarksError {
    #[error("the bookmarks file is not an object with a list of items")]
    Malformed,
    #[error("no bookmark or group at {0:?}")]
    NoSuchPosition(Vec<usize>),
    #[error("a group cannot be moved inside itself")]
    IntoItself,
}

/// Obsidian's `.obsidian/bookmarks.json`; fields Jade does not know are kept as they are.
#[derive(Debug, Clone, PartialEq)]
pub struct Bookmarks {
    document: Vec<(String, Data)>,
}

impl Bookmarks {
    pub fn from_data(data: Data) -> Result<Self, InvalidBookmarksError> {
        let mut document = match data {
            Data::Null => Vec::new(),
            Data::Map(entries) => entries,
            _ => return Err(InvalidBookmarksError::Malformed),
        };
        match document.iter().find(|(key, _)| key == ITEMS) {
            None => document.push((ITEMS.to_string(), Data::List(Vec::new()))),
            Some((_, Data::List(items))) if items.iter().all(is_well_formed) => {}
            Some(_) => return Err(InvalidBookmarksError::Malformed),
        }
        Ok(Self { document })
    }

    pub fn items(&self) -> Vec<Bookmark> {
        self.root().iter().map(bookmark).collect()
    }

    pub fn add(
        &mut self,
        group: &[usize],
        new: NewBookmark,
        ctime: f64,
    ) -> Result<(), InvalidBookmarksError> {
        let items = self.list_at(group)?;
        items.push(entry(new, ctime));
        Ok(())
    }

    pub fn remove(&mut self, position: &[usize]) -> Result<(), InvalidBookmarksError> {
        self.take(position).map(|_| ())
    }

    /// Moves a bookmark to `to`, a position read before the move; an index one past the
    /// end of a list appends to it.
    pub fn move_to(&mut self, from: &[usize], to: &[usize]) -> Result<(), InvalidBookmarksError> {
        let Some((index, group)) = to.split_last() else {
            return Err(InvalidBookmarksError::NoSuchPosition(to.to_vec()));
        };
        if to.starts_with(from) {
            return Err(InvalidBookmarksError::IntoItself);
        }
        if *index > self.list_at(group)?.len() {
            return Err(InvalidBookmarksError::NoSuchPosition(to.to_vec()));
        }
        let moved = self.take(from)?;
        let (group, index) = shifted_after_removal(from, group, *index);
        let items = self.list_at(&group)?;
        items.insert(index, moved);
        Ok(())
    }

    pub fn to_data(&self) -> Data {
        Data::Map(self.document.clone())
    }

    fn root(&self) -> &[Data] {
        self.document
            .iter()
            .find(|(key, _)| key == ITEMS)
            .and_then(|(_, items)| items.as_list())
            .unwrap_or_default()
    }

    fn take(&mut self, position: &[usize]) -> Result<Data, InvalidBookmarksError> {
        let missing = || InvalidBookmarksError::NoSuchPosition(position.to_vec());
        let (index, group) = position.split_last().ok_or_else(missing)?;
        let items = self.list_at(group)?;
        if *index >= items.len() {
            return Err(missing());
        }
        Ok(items.remove(*index))
    }

    fn list_at(&mut self, group: &[usize]) -> Result<&mut Vec<Data>, InvalidBookmarksError> {
        let missing = || InvalidBookmarksError::NoSuchPosition(group.to_vec());
        let mut items = items_of(&mut self.document).ok_or(InvalidBookmarksError::Malformed)?;
        for index in group {
            let Some(Data::Map(entries)) = items.get_mut(*index) else {
                return Err(missing());
            };
            if !is_group(entries) {
                return Err(missing());
            }
            items = items_of(entries).ok_or_else(missing)?;
        }
        Ok(items)
    }
}

fn shifted_after_removal(from: &[usize], group: &[usize], index: usize) -> (Vec<usize>, usize) {
    let mut group = group.to_vec();
    let mut index = index;
    let Some((removed, parent)) = from.split_last() else {
        return (group, index);
    };
    let depth = parent.len();
    if group.len() > depth && group.starts_with(parent) && group[depth] > *removed {
        group[depth] -= 1;
    } else if group.as_slice() == parent && index > *removed {
        index -= 1;
    }
    (group, index)
}

fn items_of(entries: &mut Vec<(String, Data)>) -> Option<&mut Vec<Data>> {
    if !entries.iter().any(|(key, _)| key == ITEMS) {
        entries.push((ITEMS.to_string(), Data::List(Vec::new())));
    }
    match entries.iter_mut().find(|(key, _)| key == ITEMS) {
        Some((_, Data::List(items))) => Some(items),
        _ => None,
    }
}

fn is_group(entries: &[(String, Data)]) -> bool {
    entries
        .iter()
        .any(|(key, value)| key == "type" && value.as_text() == Some("group"))
}

fn is_well_formed(item: &Data) -> bool {
    match item {
        Data::Map(entries) if is_group(entries) => match item.get(ITEMS) {
            None => true,
            Some(Data::List(items)) => items.iter().all(is_well_formed),
            Some(_) => false,
        },
        Data::Map(_) => true,
        _ => false,
    }
}

fn bookmark(item: &Data) -> Bookmark {
    let text = |key: &str| item.get(key).and_then(Data::as_text).map(str::to_string);
    Bookmark {
        kind: text("type").unwrap_or_default(),
        title: text("title"),
        path: text("path"),
        subpath: text("subpath"),
        query: text("query"),
        items: item
            .get(ITEMS)
            .and_then(Data::as_list)
            .unwrap_or_default()
            .iter()
            .map(bookmark)
            .collect(),
    }
}

fn entry(new: NewBookmark, ctime: f64) -> Data {
    let text = |key: &str, value: String| (key.to_string(), Data::Text(value));
    let mut entries = Vec::new();
    match new {
        NewBookmark::File { path, subpath } => {
            entries.push(text("type", "file".to_string()));
            entries.push(("ctime".to_string(), Data::Number(ctime)));
            entries.push(text("path", path));
            if let Some(subpath) = subpath {
                entries.push(text("subpath", subpath));
            }
        }
        NewBookmark::Folder { path } => {
            entries.push(text("type", "folder".to_string()));
            entries.push(("ctime".to_string(), Data::Number(ctime)));
            entries.push(text("path", path));
        }
        NewBookmark::Search { query } => {
            entries.push(text("type", "search".to_string()));
            entries.push(("ctime".to_string(), Data::Number(ctime)));
            entries.push(text("query", query));
        }
        NewBookmark::Group { title } => {
            entries.push(text("type", "group".to_string()));
            entries.push(("ctime".to_string(), Data::Number(ctime)));
            entries.push(("items".to_string(), Data::List(Vec::new())));
            entries.push(text("title", title));
        }
    }
    Data::Map(entries)
}
