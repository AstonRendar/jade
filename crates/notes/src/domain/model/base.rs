use super::CardLayout;
use crate::domain::value_object::{Data, Expression, InvalidExpressionError};

const DEFAULT_VIEW_KIND: &str = "table";
const DEFAULT_COLUMN: &str = "file.name";

#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    All(Vec<Filter>),
    Any(Vec<Filter>),
    None(Vec<Filter>),
    Expression(Expression),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub key: String,
    pub expression: Expression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SortKey {
    pub column: Column,
    pub descending: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Summary {
    Average,
    Min,
    Max,
    Sum,
    Range,
    Median,
    Stddev,
    Earliest,
    Latest,
    Checked,
    Unchecked,
    Empty,
    Filled,
    Unique,
}

impl Summary {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "Average" => Self::Average,
            "Min" => Self::Min,
            "Max" => Self::Max,
            "Sum" => Self::Sum,
            "Range" => Self::Range,
            "Median" => Self::Median,
            "Stddev" => Self::Stddev,
            "Earliest" => Self::Earliest,
            "Latest" => Self::Latest,
            "Checked" => Self::Checked,
            "Unchecked" => Self::Unchecked,
            "Empty" => Self::Empty,
            "Filled" => Self::Filled,
            "Unique" => Self::Unique,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Average => "Average",
            Self::Min => "Min",
            Self::Max => "Max",
            Self::Sum => "Sum",
            Self::Range => "Range",
            Self::Median => "Median",
            Self::Stddev => "Stddev",
            Self::Earliest => "Earliest",
            Self::Latest => "Latest",
            Self::Checked => "Checked",
            Self::Unchecked => "Unchecked",
            Self::Empty => "Empty",
            Self::Filled => "Filled",
            Self::Unique => "Unique",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BaseView {
    pub kind: String,
    pub name: String,
    pub filter: Option<Filter>,
    pub columns: Vec<Column>,
    pub sort: Vec<SortKey>,
    pub group_by: Option<SortKey>,
    pub limit: Option<usize>,
    pub column_sizes: Vec<(String, u32)>,
    /// Column key and the name of a built-in summary or of one of the base's summary formulas.
    pub summaries: Vec<(String, String)>,
    pub image: Option<Column>,
    pub cards: CardLayout,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Base {
    pub filter: Option<Filter>,
    pub formulas: Vec<(String, Expression)>,
    pub summaries: Vec<(String, Expression)>,
    pub display_names: Vec<(String, String)>,
    pub views: Vec<BaseView>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidBaseError {
    #[error("invalid expression `{0}`")]
    Expression(String),
    #[error("invalid section `{0}`")]
    Section(String),
}

impl From<InvalidExpressionError> for InvalidBaseError {
    fn from(error: InvalidExpressionError) -> Self {
        Self::Expression(error.0)
    }
}

impl Base {
    pub fn from_data(data: &Data) -> Result<Self, InvalidBaseError> {
        if !matches!(data, Data::Map(_) | Data::Null) {
            return Err(InvalidBaseError::Section("base".to_string()));
        }
        let views = match data.get("views") {
            Some(Data::List(views)) => views.iter().map(view).collect::<Result<_, _>>()?,
            Some(Data::Null) | None => Vec::new(),
            Some(_) => return Err(InvalidBaseError::Section("views".to_string())),
        };
        Ok(Self {
            filter: present(data.get("filters")).map(filter).transpose()?,
            formulas: formulas(data.get("formulas"))?,
            summaries: formulas(data.get("summaries"))?,
            display_names: display_names(data.get("properties")),
            views: if views.is_empty() {
                vec![default_view()?]
            } else {
                views
            },
        })
    }

    pub fn display_name(&self, key: &str) -> Option<&str> {
        let bare = key.strip_prefix("note.").unwrap_or(key);
        self.display_names
            .iter()
            .find(|(name, _)| name.strip_prefix("note.").unwrap_or(name) == bare)
            .map(|(_, label)| label.as_str())
    }
}

fn default_view() -> Result<BaseView, InvalidBaseError> {
    Ok(BaseView {
        kind: DEFAULT_VIEW_KIND.to_string(),
        name: String::new(),
        filter: None,
        columns: vec![column(DEFAULT_COLUMN)?],
        sort: Vec::new(),
        group_by: None,
        limit: None,
        column_sizes: Vec::new(),
        summaries: Vec::new(),
        image: None,
        cards: CardLayout::default(),
    })
}

fn view(data: &Data) -> Result<BaseView, InvalidBaseError> {
    let text = |key: &str| data.get(key).and_then(Data::as_text).map(str::to_string);
    let columns = match data.get("order").and_then(Data::as_list) {
        Some(keys) if !keys.is_empty() => keys
            .iter()
            .filter_map(Data::as_text)
            .map(column)
            .collect::<Result<_, _>>()?,
        _ => vec![column(DEFAULT_COLUMN)?],
    };
    Ok(BaseView {
        kind: text("type").unwrap_or_else(|| DEFAULT_VIEW_KIND.to_string()),
        name: text("name").unwrap_or_default(),
        filter: present(data.get("filters")).map(filter).transpose()?,
        columns,
        sort: sort_keys(data.get("sort"))?,
        group_by: data.get("groupBy").map(sort_key).transpose()?.flatten(),
        limit: data
            .get("limit")
            .and_then(Data::as_number)
            .filter(|limit| *limit >= 1.0)
            .map(|limit| limit as usize),
        column_sizes: data
            .get("columnSize")
            .and_then(Data::as_map)
            .unwrap_or_default()
            .iter()
            .filter_map(|(key, width)| {
                width
                    .as_number()
                    .filter(|width| *width > 0.0)
                    .map(|width| (key.clone(), width as u32))
            })
            .collect(),
        summaries: data
            .get("summaries")
            .and_then(Data::as_map)
            .unwrap_or_default()
            .iter()
            .filter_map(|(key, name)| name.as_text().map(|name| (key.clone(), name.to_string())))
            .collect(),
        image: text("image")
            .filter(|key| !key.is_empty())
            .map(|key| column(&key))
            .transpose()?,
        cards: CardLayout {
            size: positive(data.get("cardSize")).map(|size| size as u32),
            fit_contain: text("imageFit").is_some_and(|fit| fit == "contain"),
            aspect_ratio: positive(data.get("imageAspectRatio")),
        },
    })
}

fn positive(data: Option<&Data>) -> Option<f64> {
    data.and_then(Data::as_number)
        .filter(|number| *number > 0.0)
}

fn column(key: &str) -> Result<Column, InvalidBaseError> {
    Ok(Column {
        key: key.to_string(),
        expression: Expression::parse(key)?,
    })
}

fn sort_keys(data: Option<&Data>) -> Result<Vec<SortKey>, InvalidBaseError> {
    data.and_then(Data::as_list)
        .unwrap_or_default()
        .iter()
        .filter_map(|entry| sort_key(entry).transpose())
        .collect()
}

fn sort_key(entry: &Data) -> Result<Option<SortKey>, InvalidBaseError> {
    let Some(property) = entry.get("property").and_then(Data::as_text) else {
        return Ok(None);
    };
    let descending = entry
        .get("direction")
        .and_then(Data::as_text)
        .is_some_and(|direction| direction.eq_ignore_ascii_case("desc"));
    Ok(Some(SortKey {
        column: column(property)?,
        descending,
    }))
}

fn filter(data: &Data) -> Result<Filter, InvalidBaseError> {
    match data {
        Data::Text(source) => Ok(Filter::Expression(Expression::parse(source)?)),
        Data::Map(entries) => {
            let [(operator, operands)] = entries.as_slice() else {
                return Err(InvalidBaseError::Section("filters".to_string()));
            };
            let operands = operands
                .as_list()
                .ok_or_else(|| InvalidBaseError::Section(operator.clone()))?
                .iter()
                .map(filter)
                .collect::<Result<_, _>>()?;
            match operator.as_str() {
                "and" => Ok(Filter::All(operands)),
                "or" => Ok(Filter::Any(operands)),
                "not" => Ok(Filter::None(operands)),
                other => Err(InvalidBaseError::Section(other.to_string())),
            }
        }
        _ => Err(InvalidBaseError::Section("filters".to_string())),
    }
}

fn formulas(data: Option<&Data>) -> Result<Vec<(String, Expression)>, InvalidBaseError> {
    data.and_then(Data::as_map)
        .unwrap_or_default()
        .iter()
        .map(|(name, source)| {
            let source = source.as_text().unwrap_or_default();
            Ok((name.clone(), Expression::parse(source)?))
        })
        .collect()
}

fn display_names(data: Option<&Data>) -> Vec<(String, String)> {
    data.and_then(Data::as_map)
        .unwrap_or_default()
        .iter()
        .filter_map(|(key, settings)| {
            settings
                .get("displayName")
                .and_then(Data::as_text)
                .map(|label| (key.clone(), label.to_string()))
        })
        .collect()
}

fn present(data: Option<&Data>) -> Option<&Data> {
    data.filter(|data| !matches!(data, Data::Null))
}
