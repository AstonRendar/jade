use std::ops::Range;

use super::frontmatter::Frontmatter;
use super::link_resolver::LinkResolver;
use super::wiki_link_parser::{prose_lines, without_inline_code};
use crate::domain::model::Note;
use crate::domain::value_object::NotePath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub source: NotePath,
    pub line: usize,
    pub span: Range<usize>,
    pub text: String,
}

impl Mention {
    pub fn link(&self, content: &str, reference: &str) -> String {
        let text = &content[self.span.clone()];
        if text == reference {
            format!("[[{reference}]]")
        } else {
            format!("[[{reference}|{text}]]")
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MentionFinder;

impl MentionFinder {
    pub fn find(&self, target: &NotePath, notes: &[Note]) -> Vec<Mention> {
        notes
            .iter()
            .filter(|note| note.path() != target)
            .flat_map(|note| self.in_note(target.title(), note))
            .collect()
    }

    pub fn outgoing(&self, note: &Note, notes: &[NotePath]) -> Vec<(NotePath, Mention)> {
        let resolver = LinkResolver::new(notes);
        let mut titles: Vec<String> = notes
            .iter()
            .map(|path| path.title().to_lowercase())
            .collect();
        titles.sort();
        titles.dedup();
        let mut found: Vec<(NotePath, Mention)> = titles
            .iter()
            .filter_map(|title| resolver.resolve(title))
            .filter(|target| target != note.path())
            .flat_map(|target| {
                self.in_note(target.title(), note)
                    .into_iter()
                    .map(move |mention| (target.clone(), mention))
            })
            .collect();
        found.sort_by_key(|(_, mention)| (mention.span.start, std::cmp::Reverse(mention.span.end)));
        let mut covered = 0;
        found.retain(|(_, mention)| {
            let keep = mention.span.start >= covered;
            covered = covered.max(mention.span.end);
            keep
        });
        found
    }

    pub fn in_note(&self, title: &str, note: &Note) -> Vec<Mention> {
        let content = note.content();
        let body_start = content.len() - Frontmatter::split(content).body.len();
        let title: Vec<char> = title.chars().flat_map(char::to_lowercase).collect();
        if title.is_empty() {
            return Vec::new();
        }
        prose_lines(content)
            .into_iter()
            .filter(|prose| prose.start >= body_start)
            .flat_map(|prose| {
                let masked = without_links(&without_inline_code(prose.text));
                occurrences(&masked, &title)
                    .into_iter()
                    .map(move |span| Mention {
                        source: note.path().clone(),
                        line: prose.number,
                        span: prose.start + span.start..prose.start + span.end,
                        text: prose.text.trim().to_string(),
                    })
            })
            .collect()
    }
}

fn without_links(line: &str) -> String {
    let mut masked = line.to_string();
    let mut from = 0;
    while let Some(open) = masked[from..].find('[').map(|open| from + open) {
        let end = if masked[open..].starts_with("[[") {
            masked[open..].find("]]").map(|close| open + close + 2)
        } else {
            masked[open..].find("](").and_then(|middle| {
                masked[open + middle..]
                    .find(')')
                    .map(|close| open + middle + close + 1)
            })
        };
        let Some(end) = end else {
            from = open + 1;
            continue;
        };
        masked.replace_range(open..end, &" ".repeat(end - open));
        from = end;
    }
    masked
}

fn occurrences(line: &str, title: &[char]) -> Vec<Range<usize>> {
    let characters: Vec<(usize, char)> = line.char_indices().collect();
    let mut found = Vec::new();
    let mut index = 0;
    while index + title.len() <= characters.len() {
        let matches = characters[index..index + title.len()]
            .iter()
            .zip(title)
            .all(|((_, character), expected)| {
                character.to_lowercase().eq(std::iter::once(*expected))
            });
        let before = index.checked_sub(1).map(|previous| characters[previous].1);
        let after = characters
            .get(index + title.len())
            .map(|(_, character)| *character);
        if matches && !is_word(before) && !is_word(after) {
            let start = characters[index].0;
            let end = after.map_or(line.len(), |_| characters[index + title.len()].0);
            found.push(start..end);
            index += title.len();
        } else {
            index += 1;
        }
    }
    found
}

fn is_word(character: Option<char>) -> bool {
    character.is_some_and(char::is_alphanumeric)
}
