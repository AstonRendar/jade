use std::ops::Range;

use super::link_writer::percent_encoded;
use super::wiki_link_parser::LocatedLink;
use super::{LinkResolver, WikiLinkParser};
use crate::domain::value_object::{is_relative, relative_path, NotePath};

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
        let path = relative_path(source.as_vault_path(), target.without_extension());
        if path.starts_with("../") {
            path
        } else {
            format!("./{path}")
        }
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
