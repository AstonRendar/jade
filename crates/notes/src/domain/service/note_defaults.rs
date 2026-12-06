use crate::domain::model::{Base, BaseView, Filter};
use crate::domain::value_object::{BinaryOperator, Data, Expression};

const FILE: &str = "file";
const NOTE: &str = "note";
const IN_FOLDER: &str = "inFolder";
const HAS_TAG: &str = "hasTag";
const TAGS: &str = "tags";

/// What a note added from a base view starts with so that the view shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct NoteDefaults {
    pub folder: Option<String>,
    pub properties: Vec<(String, Data)>,
}

/// Reads the conditions every row of a view must meet (`property == value`,
/// `file.inFolder(...)`, `file.hasTag(...)`) and ignores the rest.
pub struct NoteDefaultsReader;

impl NoteDefaultsReader {
    pub fn read(&self, base: &Base, view: &BaseView) -> NoteDefaults {
        let mut defaults = NoteDefaults {
            folder: None,
            properties: Vec::new(),
        };
        for filter in [&base.filter, &view.filter].into_iter().flatten() {
            filter_defaults(filter, &mut defaults);
        }
        defaults
    }
}

fn filter_defaults(filter: &Filter, defaults: &mut NoteDefaults) {
    match filter {
        Filter::All(filters) => filters
            .iter()
            .for_each(|filter| filter_defaults(filter, defaults)),
        Filter::Expression(expression) => expression_defaults(expression, defaults),
        Filter::Any(_) | Filter::None(_) => {}
    }
}

fn expression_defaults(expression: &Expression, defaults: &mut NoteDefaults) {
    match expression {
        Expression::Binary(BinaryOperator::And, left, right) => {
            expression_defaults(left, defaults);
            expression_defaults(right, defaults);
        }
        Expression::Binary(BinaryOperator::Equal, left, right) => {
            if let Some((name, value)) = equality(left, right).or_else(|| equality(right, left)) {
                set(defaults, name, value);
            }
        }
        Expression::Call(callee, arguments) => match file_method(callee) {
            Some(IN_FOLDER) => {
                if let [Expression::Text(folder)] = arguments.as_slice() {
                    defaults.folder = Some(folder.trim_matches('/').to_string());
                }
            }
            Some(HAS_TAG) => {
                for argument in arguments {
                    if let Expression::Text(tag) = argument {
                        add_tag(defaults, tag.trim_start_matches('#'));
                    }
                }
            }
            _ => {}
        },
        _ => {}
    }
}

fn equality(property: &Expression, value: &Expression) -> Option<(String, Data)> {
    let name = match property {
        Expression::Identifier(name) if name != FILE && name != NOTE => name.clone(),
        Expression::Member(object, name) if **object == Expression::Identifier(NOTE.into()) => {
            name.clone()
        }
        _ => return None,
    };
    let value = match value {
        Expression::Text(text) => Data::Text(text.clone()),
        Expression::Number(number) => Data::Number(*number),
        Expression::Boolean(flag) => Data::Boolean(*flag),
        _ => return None,
    };
    Some((name, value))
}

fn file_method(callee: &Expression) -> Option<&str> {
    match callee {
        Expression::Member(object, method) if **object == Expression::Identifier(FILE.into()) => {
            Some(method)
        }
        _ => None,
    }
}

fn set(defaults: &mut NoteDefaults, name: String, value: Data) {
    match defaults.properties.iter_mut().find(|(key, _)| *key == name) {
        Some((_, current)) => *current = value,
        None => defaults.properties.push((name, value)),
    }
}

fn add_tag(defaults: &mut NoteDefaults, tag: &str) {
    let tag = Data::Text(tag.to_string());
    match defaults.properties.iter_mut().find(|(key, _)| key == TAGS) {
        Some((_, Data::List(tags))) => {
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        Some((_, current)) => *current = Data::List(vec![current.clone(), tag]),
        None => defaults
            .properties
            .push((TAGS.to_string(), Data::List(vec![tag]))),
    }
}
