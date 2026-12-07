use crate::domain::model::Note;
use crate::domain::value_object::{Data, NotePath, SearchDocument, SearchQuery};

const DEFAULT_LIMIT: usize = 300;
const TITLE_LINE: usize = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub path: NotePath,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchableNote {
    pub note: Note,
    pub tags: Vec<String>,
    pub properties: Vec<(String, Data)>,
}

#[derive(Debug, Clone, Copy)]
pub struct NoteSearch {
    limit: usize,
}

impl NoteSearch {
    pub fn with_limit(limit: usize) -> Self {
        Self { limit }
    }

    pub fn search(&self, query: &SearchQuery, notes: &[SearchableNote]) -> Vec<SearchHit> {
        notes
            .iter()
            .filter(|searchable| query.matches_document(&document_of(searchable)))
            .flat_map(|searchable| hits_in(query, &searchable.note))
            .take(self.limit)
            .collect()
    }
}

impl Default for NoteSearch {
    fn default() -> Self {
        Self::with_limit(DEFAULT_LIMIT)
    }
}

fn document_of(searchable: &SearchableNote) -> SearchDocument<'_> {
    SearchDocument {
        title: searchable.note.path().title(),
        path: searchable.note.path().as_str(),
        content: searchable.note.content(),
        tags: &searchable.tags,
        properties: &searchable.properties,
    }
}

fn hits_in(query: &SearchQuery, note: &Note) -> Vec<SearchHit> {
    let title = note.path().title();
    let lines: Vec<SearchHit> = note
        .content()
        .lines()
        .enumerate()
        .filter(|(_, line)| query.highlights(line))
        .map(|(index, line)| hit(note, index + 1, line.trim()))
        .collect();
    if lines.is_empty() || query.highlights(title) {
        std::iter::once(hit(note, TITLE_LINE, title))
            .chain(lines)
            .collect()
    } else {
        lines
    }
}

fn hit(note: &Note, line: usize, text: &str) -> SearchHit {
    SearchHit {
        path: note.path().clone(),
        line,
        text: text.to_string(),
    }
}
