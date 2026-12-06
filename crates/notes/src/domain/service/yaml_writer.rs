use crate::domain::value_object::Data;

const RESERVED_WORDS: [&str; 10] = [
    "true", "false", "yes", "no", "on", "off", "null", "~", "True", "False",
];
const INDICATORS: [char; 18] = [
    '-', '?', ':', ',', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '\'', '"', '%', '@',
];

/// Writes data as block YAML that Obsidian reads back to the same values.
#[derive(Debug, Clone, Copy, Default)]
pub struct YamlWriter;

impl YamlWriter {
    pub fn write(&self, data: &Data) -> String {
        let mut yaml = String::new();
        match data {
            Data::Map(entries) => {
                for (key, value) in entries {
                    mapping_entry(&mut yaml, key, value, 0);
                }
            }
            other => {
                yaml.push_str(&inline(other));
                yaml.push('\n');
            }
        }
        yaml
    }
}

fn mapping_entry(yaml: &mut String, key: &str, value: &Data, indent: usize) {
    yaml.push_str(&" ".repeat(indent));
    yaml.push_str(&scalar(key));
    yaml.push(':');
    after_key(yaml, value, indent);
}

fn after_key(yaml: &mut String, value: &Data, indent: usize) {
    match value {
        Data::List(items) if items.is_empty() => yaml.push_str(" []\n"),
        Data::List(items) => {
            yaml.push('\n');
            for item in items {
                sequence_item(yaml, item, indent + 2);
            }
        }
        Data::Map(entries) if entries.is_empty() => yaml.push_str(" {}\n"),
        Data::Map(entries) => {
            yaml.push('\n');
            for (key, nested) in entries {
                mapping_entry(yaml, key, nested, indent + 2);
            }
        }
        Data::Null => yaml.push('\n'),
        other => {
            yaml.push(' ');
            yaml.push_str(&inline(other));
            yaml.push('\n');
        }
    }
}

fn sequence_item(yaml: &mut String, item: &Data, indent: usize) {
    yaml.push_str(&" ".repeat(indent));
    yaml.push('-');
    match item {
        Data::Map(entries) if !entries.is_empty() => {
            for (position, (key, value)) in entries.iter().enumerate() {
                if position == 0 {
                    yaml.push(' ');
                    yaml.push_str(&scalar(key));
                    yaml.push(':');
                    after_key(yaml, value, indent + 2);
                } else {
                    mapping_entry(yaml, key, value, indent + 2);
                }
            }
        }
        other => after_key(yaml, other, indent),
    }
}

fn inline(value: &Data) -> String {
    match value {
        Data::Boolean(flag) => flag.to_string(),
        Data::Number(number) if number.fract() == 0.0 && number.abs() < 1e15 => {
            format!("{}", *number as i64)
        }
        Data::Number(number) => number.to_string(),
        Data::Text(text) => scalar(text),
        _ => String::new(),
    }
}

fn scalar(text: &str) -> String {
    if needs_quotes(text) {
        let escaped = text
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n");
        format!("\"{escaped}\"")
    } else {
        text.to_string()
    }
}

fn needs_quotes(text: &str) -> bool {
    text.is_empty()
        || text.trim() != text
        || text.starts_with(INDICATORS)
        || text.contains(": ")
        || text.contains(" #")
        || text.ends_with(':')
        || text.contains(['\n', '\t'])
        || RESERVED_WORDS.contains(&text)
        || text.parse::<f64>().is_ok()
}
