use regex::Regex;

/// Obsidian's `userIgnoreFilters`: path prefixes, or regular expressions between slashes.
#[derive(Debug, Clone)]
pub struct ExcludedFiles {
    filters: Vec<Filter>,
}

#[derive(Debug, Clone)]
enum Filter {
    Prefix(String),
    Pattern(Regex),
}

impl ExcludedFiles {
    /// Invalid regular expressions exclude nothing.
    pub fn new(filters: &[String]) -> Self {
        Self {
            filters: filters
                .iter()
                .filter_map(|filter| Filter::parse(filter))
                .collect(),
        }
    }

    pub fn excludes(&self, path: &str) -> bool {
        self.filters.iter().any(|filter| match filter {
            Filter::Prefix(prefix) => path.starts_with(prefix.as_str()),
            Filter::Pattern(pattern) => pattern.is_match(path),
        })
    }
}

impl Filter {
    fn parse(filter: &str) -> Option<Self> {
        match filter
            .strip_prefix('/')
            .and_then(|rest| rest.strip_suffix('/'))
        {
            Some(pattern) => Regex::new(pattern).ok().map(Self::Pattern),
            None => Some(Self::Prefix(filter.to_string())),
        }
    }
}
