use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::domain::value_object::WikiLink;

const FENCES: [&str; 2] = ["```", "~~~"];

static MARKDOWN_LINK: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"(!?)\[([^\[\]]*)\]\(\s*(?:<([^<>\n]*)>|([^\s()<>]+))(?:\s+"[^"]*")?\s*\)"#).ok()
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedLink {
    pub line: usize,
    pub link: WikiLink,
    pub target_span: Range<usize>,
    /// A Markdown link (`[text](path)`), whose target is written percent-encoded.
    pub markdown: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct WikiLinkParser;

impl WikiLinkParser {
    pub fn parse(&self, content: &str) -> Vec<LocatedLink> {
        prose_lines(content)
            .into_iter()
            .flat_map(|prose| {
                let text = without_inline_code(prose.text);
                let mut links: Vec<(WikiLink, Range<usize>, bool)> = links_in(&text)
                    .into_iter()
                    .map(|(link, span)| (link, span, false))
                    .chain(
                        markdown_links_in(&text)
                            .into_iter()
                            .map(|(link, span)| (link, span, true)),
                    )
                    .collect();
                links.sort_by_key(|(_, span, _)| span.start);
                links
                    .into_iter()
                    .map(move |(link, span, markdown)| LocatedLink {
                        line: prose.number,
                        link,
                        target_span: prose.start + span.start..prose.start + span.end,
                        markdown,
                    })
            })
            .collect()
    }
}

pub(crate) struct ProseLine<'a> {
    pub number: usize,
    pub start: usize,
    pub text: &'a str,
}

pub(crate) fn prose_lines(content: &str) -> Vec<ProseLine<'_>> {
    let mut inside_fence = false;
    let mut lines = Vec::new();
    let mut start = 0;
    for (index, raw_line) in content.split_inclusive('\n').enumerate() {
        let text = raw_line.trim_end_matches(['\n', '\r']);
        if FENCES
            .iter()
            .any(|fence| text.trim_start().starts_with(fence))
        {
            inside_fence = !inside_fence;
        } else if !inside_fence {
            lines.push(ProseLine {
                number: index + 1,
                start,
                text,
            });
        }
        start += raw_line.len();
    }
    lines
}

pub(crate) fn without_inline_code(line: &str) -> String {
    let mut inside_code = false;
    line.chars()
        .map(|character| {
            if character == '`' {
                inside_code = !inside_code;
                " ".to_string()
            } else if inside_code {
                " ".repeat(character.len_utf8())
            } else {
                character.to_string()
            }
        })
        .collect()
}

fn links_in(line: &str) -> Vec<(WikiLink, Range<usize>)> {
    let mut links = Vec::new();
    let mut consumed = 0;
    while let Some(close) = line[consumed..].find("]]") {
        let close = consumed + close;
        if let Some(open) = line[consumed..close].rfind("[[") {
            let inner_start = consumed + open + 2;
            let embed = line[..consumed + open].ends_with('!');
            if let Some(parsed) = parse_inner(&line[inner_start..close], inner_start, embed) {
                links.push(parsed);
            }
        }
        consumed = close + 2;
    }
    links
}

fn parse_inner(inner: &str, offset: usize, embed: bool) -> Option<(WikiLink, Range<usize>)> {
    let (reference, alias) = match inner.split_once('|') {
        Some((reference, alias)) => (reference, Some(alias)),
        None => (inner, None),
    };
    let (target, heading) = match reference.split_once('#') {
        Some((target, heading)) => (target, Some(heading)),
        None => (reference, None),
    };
    let link = WikiLink::new(target, heading, alias, embed).ok()?;
    let leading = target.len() - target.trim_start().len();
    let start = offset + leading;
    Some((link, start..start + target.trim().len()))
}

fn markdown_links_in(line: &str) -> Vec<(WikiLink, Range<usize>)> {
    let Some(pattern) = MARKDOWN_LINK.as_ref() else {
        return Vec::new();
    };
    pattern
        .captures_iter(line)
        .filter_map(|captures| {
            let destination = captures.get(3).or_else(|| captures.get(4))?;
            let written = destination.as_str();
            if is_external(written) {
                return None;
            }
            let (path, heading) = match written.split_once('#') {
                Some((path, heading)) => (path, Some(percent_decoded(heading))),
                None => (written, None),
            };
            let embed = captures
                .get(1)
                .is_some_and(|bang| !bang.as_str().is_empty());
            let alias = captures.get(2).map(|text| text.as_str());
            let link =
                WikiLink::new(&percent_decoded(path), heading.as_deref(), alias, embed).ok()?;
            let start = destination.start();
            Some((link, start..start + path.len()))
        })
        .collect()
}

fn is_external(destination: &str) -> bool {
    destination.starts_with('#')
        || destination.split_once(':').is_some_and(|(scheme, _)| {
            !scheme.is_empty()
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        })
}

fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                decoded.push(byte);
                at += 3;
            }
            None => {
                decoded.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}
