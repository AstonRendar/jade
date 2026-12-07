use regex::Regex;

use super::{fold, Data};

#[derive(Debug, Clone)]
pub struct SearchQuery {
    text: String,
    expression: Expression,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("search query is empty")]
pub struct EmptySearchQueryError;

pub struct SearchDocument<'a> {
    pub title: &'a str,
    pub path: &'a str,
    pub content: &'a str,
    pub tags: &'a [String],
    pub properties: &'a [(String, Data)],
}

#[derive(Debug, Clone)]
enum Expression {
    All(Vec<Expression>),
    Any(Vec<Expression>),
    Not(Box<Expression>),
    Term(Matcher),
    Scoped(Scope, Box<Expression>),
    Tag(String),
    Property(String, Option<Box<Expression>>),
    Task(TaskState, Box<Expression>),
}

#[derive(Debug, Clone)]
enum Matcher {
    Text(String),
    Exact(String),
    Pattern(Regex),
}

#[derive(Debug, Clone, Copy)]
enum Scope {
    File,
    Path,
    Content,
    Line,
    Block,
    Section,
}

#[derive(Debug, Clone, Copy)]
enum TaskState {
    Any,
    Todo,
    Done,
}

#[derive(Clone, Copy)]
enum Unit<'a> {
    Document(&'a SearchDocument<'a>),
    Text(&'a str),
}

impl SearchQuery {
    pub fn parse(raw: &str) -> Result<Self, EmptySearchQueryError> {
        let text = raw.trim();
        let expression = Parser::new(text).disjunction();
        if matches!(&expression, Expression::All(terms) if terms.is_empty()) {
            return Err(EmptySearchQueryError);
        }
        Ok(Self {
            text: text.to_string(),
            expression,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn matches(&self, text: &str) -> bool {
        self.evaluate(&self.expression, Unit::Text(text))
    }

    pub fn matches_document(&self, document: &SearchDocument) -> bool {
        self.evaluate(&self.expression, Unit::Document(document))
    }

    pub fn highlights(&self, text: &str) -> bool {
        highlighted(&self.expression, text, false)
    }

    fn evaluate(&self, expression: &Expression, unit: Unit) -> bool {
        match expression {
            Expression::All(terms) => terms.iter().all(|term| self.evaluate(term, unit)),
            Expression::Any(terms) => terms.iter().any(|term| self.evaluate(term, unit)),
            Expression::Not(term) => !self.evaluate(term, unit),
            Expression::Term(matcher) => match unit {
                Unit::Document(document) => {
                    matcher.matches(document.title) || matcher.matches(document.content)
                }
                Unit::Text(text) => matcher.matches(text),
            },
            Expression::Scoped(scope, term) => match unit {
                Unit::Document(document) => scoped_texts(*scope, document)
                    .iter()
                    .any(|text| self.evaluate(term, Unit::Text(text))),
                Unit::Text(text) => self.evaluate(term, Unit::Text(text)),
            },
            Expression::Tag(tag) => match unit {
                Unit::Document(document) => document.tags.iter().any(|candidate| {
                    let candidate = fold(candidate);
                    candidate == *tag || candidate.starts_with(&format!("{tag}/"))
                }),
                Unit::Text(text) => fold(text).contains(&format!("#{tag}")),
            },
            Expression::Property(name, value) => match unit {
                Unit::Document(document) => document
                    .properties
                    .iter()
                    .filter(|(key, _)| fold(key) == *name)
                    .any(|(_, data)| match value {
                        None => true,
                        Some(value) => texts_of(data)
                            .iter()
                            .any(|text| self.evaluate(value, Unit::Text(text))),
                    }),
                Unit::Text(_) => false,
            },
            Expression::Task(state, term) => {
                let text = match unit {
                    Unit::Document(document) => document.content,
                    Unit::Text(text) => text,
                };
                text.lines().filter_map(task_of).any(|(done, task)| {
                    let wanted = match state {
                        TaskState::Any => true,
                        TaskState::Todo => !done,
                        TaskState::Done => done,
                    };
                    wanted && self.evaluate(term, Unit::Text(task))
                })
            }
        }
    }
}

impl Matcher {
    fn matches(&self, text: &str) -> bool {
        match self {
            Self::Text(folded) => fold(text).contains(folded),
            Self::Exact(exact) => text.contains(exact.as_str()),
            Self::Pattern(pattern) => pattern.is_match(text),
        }
    }
}

fn highlighted(expression: &Expression, text: &str, negated: bool) -> bool {
    match expression {
        Expression::All(terms) | Expression::Any(terms) => {
            terms.iter().any(|term| highlighted(term, text, negated))
        }
        Expression::Not(term) => highlighted(term, text, !negated),
        Expression::Term(matcher) => !negated && matcher.matches(text),
        Expression::Scoped(Scope::Content | Scope::Line | Scope::Block | Scope::Section, term) => {
            highlighted(term, text, negated)
        }
        Expression::Tag(tag) => !negated && fold(text).contains(&format!("#{tag}")),
        Expression::Scoped(..) | Expression::Property(..) | Expression::Task(..) => false,
    }
}

fn task_of(line: &str) -> Option<(bool, &str)> {
    let line = line.trim_start();
    let after_marker = match line.strip_prefix(['-', '*', '+']) {
        Some(rest) => rest,
        None => {
            let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            line.get(digits..)
                .filter(|_| digits > 0)?
                .strip_prefix(['.', ')'])?
        }
    };
    let rest = after_marker
        .strip_prefix(char::is_whitespace)?
        .trim_start()
        .strip_prefix('[')?;
    let mark = rest.chars().next()?;
    let text = rest[mark.len_utf8()..].strip_prefix(']')?;
    Some((mark != ' ', text.strip_prefix(' ').unwrap_or(text)))
}

fn scoped_texts<'a>(scope: Scope, document: &'a SearchDocument) -> Vec<&'a str> {
    match scope {
        Scope::File => vec![document.title],
        Scope::Path => vec![document.path],
        Scope::Content => vec![document.content],
        Scope::Line => document.content.lines().collect(),
        Scope::Block => blocks(document.content),
        Scope::Section => sections(document.content),
    }
}

fn blocks(content: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start: Option<usize> = None;
    let mut offset = 0;
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim();
        let item =
            trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ");
        if trimmed.is_empty() || item {
            if let Some(begin) = start.take() {
                found.push(&content[begin..offset]);
            }
        }
        if item {
            found.push(line);
        } else if !trimmed.is_empty() && start.is_none() {
            start = Some(offset);
        }
        offset += line.len();
    }
    if let Some(begin) = start {
        found.push(&content[begin..]);
    }
    found
}

fn sections(content: &str) -> Vec<&str> {
    let mut starts = vec![0];
    let mut offset = 0;
    for line in content.split_inclusive('\n') {
        if offset > 0 && line.starts_with('#') && line.trim_start_matches('#').starts_with(' ') {
            starts.push(offset);
        }
        offset += line.len();
    }
    starts.push(content.len());
    starts
        .windows(2)
        .map(|pair| &content[pair[0]..pair[1]])
        .collect()
}

fn texts_of(data: &Data) -> Vec<String> {
    match data {
        Data::Null | Data::Map(_) => Vec::new(),
        Data::Boolean(value) => vec![value.to_string()],
        Data::Number(value) => vec![value.to_string()],
        Data::Text(text) => vec![text.clone()],
        Data::List(items) => items.iter().flat_map(texts_of).collect(),
    }
}

struct Parser<'a> {
    rest: &'a str,
    match_case: bool,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            rest: text,
            match_case: false,
        }
    }

    fn disjunction(&mut self) -> Expression {
        let mut options = vec![self.conjunction()];
        while self.keyword("OR") {
            options.push(self.conjunction());
        }
        if options.len() == 1 {
            options.remove(0)
        } else {
            Expression::Any(options)
        }
    }

    fn conjunction(&mut self) -> Expression {
        let mut terms = Vec::new();
        loop {
            self.skip_spaces();
            if self.rest.is_empty() || self.rest.starts_with(')') || self.at_keyword("OR") {
                break;
            }
            if let Some(term) = self.unary() {
                terms.push(term);
            }
        }
        if terms.len() == 1 {
            terms.remove(0)
        } else {
            Expression::All(terms)
        }
    }

    fn unary(&mut self) -> Option<Expression> {
        if let Some(rest) = self.rest.strip_prefix('-') {
            if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
                self.rest = rest;
                return self.atom().map(|term| Expression::Not(Box::new(term)));
            }
        }
        self.atom()
    }

    fn atom(&mut self) -> Option<Expression> {
        if let Some(rest) = self.rest.strip_prefix('(') {
            self.rest = rest;
            let inner = self.disjunction();
            self.rest = self.rest.strip_prefix(')').unwrap_or(self.rest);
            return Some(inner);
        }
        if self.rest.starts_with('"') || self.rest.starts_with('/') {
            return self.matcher().map(Expression::Term);
        }
        if let Some(rest) = self.rest.strip_prefix('[') {
            let end = rest.find(']').unwrap_or(rest.len());
            let inside = &rest[..end];
            self.rest = rest.get(end + 1..).unwrap_or("");
            return Some(property(inside));
        }
        if let Some(rest) = self.rest.strip_prefix('#') {
            let word = word(rest);
            self.rest = &rest[word.len()..];
            return (!word.is_empty()).then(|| Expression::Tag(fold(word)));
        }
        if let Some(expression) = self.operator() {
            return Some(expression);
        }
        let word = word(self.rest);
        self.rest = &self.rest[word.len().max(1).min(self.rest.len())..];
        (!word.is_empty()).then(|| Expression::Term(self.text_matcher(word)))
    }

    fn text_matcher(&self, text: &str) -> Matcher {
        if self.match_case {
            Matcher::Exact(text.to_string())
        } else {
            Matcher::Text(fold(text))
        }
    }

    fn operator(&mut self) -> Option<Expression> {
        let (name, rest) = self.rest.split_once(':')?;
        let scope = match name {
            "file" => Some(Scope::File),
            "path" => Some(Scope::Path),
            "content" => Some(Scope::Content),
            "line" => Some(Scope::Line),
            "block" => Some(Scope::Block),
            "section" => Some(Scope::Section),
            _ => None,
        };
        let task = match name {
            "task" => Some(TaskState::Any),
            "task-todo" => Some(TaskState::Todo),
            "task-done" => Some(TaskState::Done),
            _ => None,
        };
        let case = match name {
            "match-case" => Some(true),
            "ignore-case" => Some(false),
            _ => None,
        };
        if scope.is_none() && task.is_none() && case.is_none() && name != "tag" {
            return None;
        }
        self.rest = rest;
        if let Some(match_case) = case {
            let outer = std::mem::replace(&mut self.match_case, match_case);
            let value = self.atom();
            self.match_case = outer;
            return value;
        }
        if name == "tag" {
            let value = rest.trim_start_matches('#');
            let word = word(value);
            self.rest = &value[word.len()..];
            return Some(Expression::Tag(fold(word)));
        }
        let value = if self.rest.is_empty() || self.rest.starts_with(char::is_whitespace) {
            Expression::All(Vec::new())
        } else {
            self.atom().unwrap_or(Expression::All(Vec::new()))
        };
        Some(match (scope, task) {
            (Some(scope), _) => Expression::Scoped(scope, Box::new(value)),
            (None, Some(task)) => Expression::Task(task, Box::new(value)),
            (None, None) => value,
        })
    }

    fn matcher(&mut self) -> Option<Matcher> {
        let quote = self.rest.chars().next()?;
        let rest = &self.rest[1..];
        let end = rest.find(quote).unwrap_or(rest.len());
        let inside = &rest[..end];
        self.rest = rest.get(end + 1..).unwrap_or("");
        if inside.is_empty() {
            return None;
        }
        Some(if quote == '/' {
            let flags = if self.match_case { "" } else { "(?i)" };
            match Regex::new(&format!("{flags}{inside}")) {
                Ok(pattern) => Matcher::Pattern(pattern),
                Err(_) => self.text_matcher(inside),
            }
        } else {
            self.text_matcher(inside)
        })
    }

    fn skip_spaces(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn at_keyword(&self, keyword: &str) -> bool {
        self.rest
            .strip_prefix(keyword)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
    }

    fn keyword(&mut self, keyword: &str) -> bool {
        self.skip_spaces();
        if self.at_keyword(keyword) {
            self.rest = &self.rest[keyword.len()..];
            return true;
        }
        false
    }
}

fn word(text: &str) -> &str {
    let end = text
        .find(|character: char| character.is_whitespace() || character == ')')
        .unwrap_or(text.len());
    &text[..end]
}

fn property(inside: &str) -> Expression {
    match inside.split_once(':') {
        Some((name, value)) => {
            let value = value.trim();
            let parsed = if value.is_empty() {
                None
            } else {
                Some(Box::new(Parser::new(value).disjunction()))
            };
            Expression::Property(fold(name.trim()), parsed)
        }
        None => Expression::Property(fold(inside.trim()), None),
    }
}
