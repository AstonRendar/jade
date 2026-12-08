use std::ops::Range;

use super::wiki_link_parser::LocatedLink;
use super::{LinkResolver, WikiLinkParser};
use crate::domain::value_object::{is_relative, NotePath};

const EXTENSION: &str = ".md";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteMove {
    pub from: NotePath,
    pub to: NotePath,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LinkRewriter;

impl LinkRewriter {
    /// Points the links of the note at `source` (before the moves) to where their targets
    /// went, also when the note itself moved and its relative links no longer reach them.
    pub fn rewrite(
        &self,
        source: &NotePath,
        content: &str,
        moves: &[NoteMove],
        before: &[NotePath],
    ) -> Option<String> {
        let after = LinkResolver::new(&paths_after(before, moves));
        let before = LinkResolver::new(before);
        let moved_source = moved(source, moves);
        let edits: Vec<(Range<usize>, String)> = WikiLinkParser
            .parse(content)
            .into_iter()
            .filter_map(|located| {
                let target = located.link.target();
                let was = before.resolve_from(source.as_vault_path(), target)?;
                let now = moved(&was, moves);
                if after
                    .resolve_from(moved_source.as_vault_path(), target)
                    .as_ref()
                    == Some(&now)
                {
                    return None;
                }
                let text = link_text(&located, &now, &moved_source, &after);
                Some((located.target_span, text))
            })
            .collect();
        if edits.is_empty() {
            return None;
        }
        let mut rewritten = content.to_string();
        for (span, text) in edits.into_iter().rev() {
            rewritten.replace_range(span, &text);
        }
        Some(rewritten)
    }
}

fn moved(path: &NotePath, moves: &[NoteMove]) -> NotePath {
    moves
        .iter()
        .find(|note_move| &note_move.from == path)
        .map_or_else(|| path.clone(), |note_move| note_move.to.clone())
}

fn paths_after(before: &[NotePath], moves: &[NoteMove]) -> Vec<NotePath> {
    before.iter().map(|path| moved(path, moves)).collect()
}

fn link_text(
    located: &LocatedLink,
    target: &NotePath,
    source: &NotePath,
    after: &LinkResolver,
) -> String {
    let original = located.link.target();
    let path = if is_relative(original) {
        relative_path(source, target)
    } else {
        let title_is_enough = after.resolve(target.title()).as_ref() == Some(target);
        if original.contains('/') || !title_is_enough {
            target.without_extension().to_string()
        } else {
            target.title().to_string()
        }
    };
    let with_extension = original.to_lowercase().ends_with(EXTENSION);
    let path = if with_extension {
        format!("{path}{EXTENSION}")
    } else {
        path
    };
    if located.markdown {
        percent_encoded(&path)
    } else {
        path
    }
}

fn relative_path(source: &NotePath, target: &NotePath) -> String {
    let folder: Vec<&str> = source
        .as_str()
        .rsplit_once('/')
        .map_or(Vec::new(), |(folder, _)| folder.split('/').collect());
    let target_parts: Vec<&str> = target.without_extension().split('/').collect();
    let shared = folder
        .iter()
        .zip(&target_parts)
        .take_while(|(left, right)| left == right)
        .count();
    let up = folder.len() - shared;
    let down = target_parts[shared..].join("/");
    if up == 0 {
        format!("./{down}")
    } else {
        format!("{}{down}", "../".repeat(up))
    }
}

fn percent_encoded(path: &str) -> String {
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
