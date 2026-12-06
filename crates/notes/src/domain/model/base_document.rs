use super::InvalidBaseError;
use crate::domain::value_object::Data;

const VIEWS: &str = "views";
const DEFAULT_KIND: &str = "table";
const DEFAULT_COLUMN: &str = "file.name";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortSetting {
    pub property: String,
    pub descending: bool,
}

/// The filters of a view as the view editor shows them; `Complex` filters are left as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterSettings {
    None,
    All(Vec<String>),
    Any(Vec<String>),
    Complex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewSettings {
    pub kind: String,
    pub name: String,
    pub order: Vec<String>,
    pub sort: Vec<SortSetting>,
    pub filters: FilterSettings,
    pub group_by: Option<SortSetting>,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewEdit {
    Configure(ViewSettings),
    Add(ViewSettings),
    /// Copies the view, keeping every key, under a new name.
    Duplicate(String),
    Delete,
}

/// A `.base` file as written, so views can be changed without losing the keys Jade does not edit.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseDocument {
    entries: Vec<(String, Data)>,
}

impl BaseDocument {
    pub fn from_data(data: Data) -> Result<Self, InvalidBaseError> {
        match data {
            Data::Map(entries) => Ok(Self { entries }),
            Data::Null => Ok(Self {
                entries: Vec::new(),
            }),
            _ => Err(InvalidBaseError::Section("base".to_string())),
        }
    }

    pub fn settings(&self, index: usize) -> Option<ViewSettings> {
        match self.views() {
            [] if index == 0 => Some(settings(&default_view())),
            views => views.get(index).map(settings),
        }
    }

    /// Applies the edit and returns the index of the view to show next.
    pub fn edit(&mut self, index: usize, edit: ViewEdit) -> Result<usize, InvalidBaseError> {
        let mut views = self.views().to_vec();
        if views.is_empty() {
            views.push(default_view());
        }
        let shown = apply(&mut views, index, edit)?;
        self.set_views(views);
        Ok(shown)
    }

    pub fn to_data(&self) -> Data {
        Data::Map(self.entries.clone())
    }

    fn views(&self) -> &[Data] {
        self.entries
            .iter()
            .find(|(key, _)| key == VIEWS)
            .and_then(|(_, views)| views.as_list())
            .unwrap_or_default()
    }

    fn set_views(&mut self, views: Vec<Data>) {
        set(&mut self.entries, VIEWS, Some(Data::List(views)));
    }
}

fn apply(views: &mut Vec<Data>, index: usize, edit: ViewEdit) -> Result<usize, InvalidBaseError> {
    if index >= views.len() {
        return Err(InvalidBaseError::Section(format!("{VIEWS}[{index}]")));
    }
    match edit {
        ViewEdit::Configure(settings) => {
            configure(&mut views[index], &settings);
            Ok(index)
        }
        ViewEdit::Add(settings) => {
            let mut view = Data::Map(Vec::new());
            configure(&mut view, &settings);
            views.push(view);
            Ok(views.len() - 1)
        }
        ViewEdit::Duplicate(name) => {
            let mut copy = views[index].clone();
            if let Data::Map(entries) = &mut copy {
                set(entries, "name", Some(Data::Text(name)));
            }
            views.insert(index + 1, copy);
            Ok(index + 1)
        }
        ViewEdit::Delete if views.len() == 1 => Err(InvalidBaseError::Section(VIEWS.to_string())),
        ViewEdit::Delete => {
            views.remove(index);
            Ok(index.saturating_sub(1))
        }
    }
}

fn default_view() -> Data {
    Data::Map(vec![
        ("type".to_string(), Data::Text(DEFAULT_KIND.to_string())),
        (
            "order".to_string(),
            Data::List(vec![Data::Text(DEFAULT_COLUMN.to_string())]),
        ),
    ])
}

fn settings(view: &Data) -> ViewSettings {
    let text = |key: &str| view.get(key).and_then(Data::as_text).map(str::to_string);
    ViewSettings {
        kind: text("type").unwrap_or_else(|| DEFAULT_KIND.to_string()),
        name: text("name").unwrap_or_default(),
        order: view
            .get("order")
            .and_then(Data::as_list)
            .unwrap_or_default()
            .iter()
            .filter_map(Data::as_text)
            .map(str::to_string)
            .collect(),
        sort: view
            .get("sort")
            .and_then(Data::as_list)
            .unwrap_or_default()
            .iter()
            .filter_map(sort_setting)
            .collect(),
        filters: filter_settings(view.get("filters")),
        group_by: view.get("groupBy").and_then(sort_setting),
        limit: view
            .get("limit")
            .and_then(Data::as_number)
            .filter(|limit| *limit >= 1.0)
            .map(|limit| limit as usize),
    }
}

fn sort_setting(data: &Data) -> Option<SortSetting> {
    Some(SortSetting {
        property: data.get("property").and_then(Data::as_text)?.to_string(),
        descending: data
            .get("direction")
            .and_then(Data::as_text)
            .is_some_and(|direction| direction.eq_ignore_ascii_case("desc")),
    })
}

fn filter_settings(data: Option<&Data>) -> FilterSettings {
    let conditions = |operands: &Data| -> Option<Vec<String>> {
        operands
            .as_list()?
            .iter()
            .map(|operand| operand.as_text().map(str::to_string))
            .collect()
    };
    match data {
        None | Some(Data::Null) => FilterSettings::None,
        Some(Data::Text(condition)) => FilterSettings::All(vec![condition.clone()]),
        Some(Data::Map(entries)) => match entries.as_slice() {
            [(operator, operands)] if operator == "and" => {
                conditions(operands).map_or(FilterSettings::Complex, FilterSettings::All)
            }
            [(operator, operands)] if operator == "or" => {
                conditions(operands).map_or(FilterSettings::Complex, FilterSettings::Any)
            }
            _ => FilterSettings::Complex,
        },
        Some(_) => FilterSettings::Complex,
    }
}

fn configure(view: &mut Data, settings: &ViewSettings) {
    if !matches!(view, Data::Map(_)) {
        *view = Data::Map(Vec::new());
    }
    let Data::Map(entries) = view else {
        return;
    };
    let texts = |items: &[String]| Data::List(items.iter().cloned().map(Data::Text).collect());
    set(entries, "type", Some(Data::Text(settings.kind.clone())));
    set(entries, "name", Some(Data::Text(settings.name.clone())));
    match &settings.filters {
        FilterSettings::Complex => {}
        FilterSettings::None => set(entries, "filters", None),
        FilterSettings::All(conditions) => set(
            entries,
            "filters",
            Some(Data::Map(vec![("and".to_string(), texts(conditions))])),
        ),
        FilterSettings::Any(conditions) => set(
            entries,
            "filters",
            Some(Data::Map(vec![("or".to_string(), texts(conditions))])),
        ),
    }
    set(entries, "order", Some(texts(&settings.order)));
    set(
        entries,
        "sort",
        (!settings.sort.is_empty())
            .then(|| Data::List(settings.sort.iter().map(sort_data).collect())),
    );
    set(
        entries,
        "groupBy",
        settings.group_by.as_ref().map(sort_data),
    );
    set(
        entries,
        "limit",
        settings.limit.map(|limit| Data::Number(limit as f64)),
    );
}

fn sort_data(setting: &SortSetting) -> Data {
    let direction = if setting.descending { "DESC" } else { "ASC" };
    Data::Map(vec![
        ("property".to_string(), Data::Text(setting.property.clone())),
        ("direction".to_string(), Data::Text(direction.to_string())),
    ])
}

fn set(entries: &mut Vec<(String, Data)>, key: &str, value: Option<Data>) {
    let position = entries.iter().position(|(name, _)| name == key);
    match (position, value) {
        (Some(position), Some(value)) => entries[position].1 = value,
        (None, Some(value)) => entries.push((key.to_string(), value)),
        (Some(position), None) => {
            entries.remove(position);
        }
        (None, None) => {}
    }
}
