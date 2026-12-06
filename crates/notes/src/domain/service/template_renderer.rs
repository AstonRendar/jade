use crate::domain::value_object::{CalendarDate, MomentFormat};

const DATE_FORMAT: &str = "YYYY-MM-DD";
const TIME_FORMAT: &str = "HH:mm";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateRenderer {
    date_format: String,
    time_format: String,
}

impl Default for TemplateRenderer {
    fn default() -> Self {
        Self::new(None, None)
    }
}

impl TemplateRenderer {
    /// Formats used by `{{date}}` and `{{time}}` when the variable has none of its own.
    pub fn new(date_format: Option<&str>, time_format: Option<&str>) -> Self {
        let chosen = |format: Option<&str>, default: &str| {
            format
                .filter(|format| !format.trim().is_empty())
                .unwrap_or(default)
                .to_string()
        };
        Self {
            date_format: chosen(date_format, DATE_FORMAT),
            time_format: chosen(time_format, TIME_FORMAT),
        }
    }

    pub fn render(
        &self,
        template: &str,
        title: &str,
        date: CalendarDate,
        time: (u32, u32),
    ) -> String {
        let mut output = String::new();
        let mut rest = template;
        while let Some(start) = rest.find("{{") {
            output.push_str(&rest[..start]);
            let Some(length) = rest[start..].find("}}") else {
                rest = &rest[start..];
                break;
            };
            let inner = &rest[start + 2..start + length];
            let (name, pattern) = match inner.split_once(':') {
                Some((name, pattern)) => (name.trim(), Some(pattern)),
                None => (inner.trim(), None),
            };
            match name.to_ascii_lowercase().as_str() {
                "title" => output.push_str(title),
                "date" => output.push_str(
                    &MomentFormat::new(pattern.or(Some(&self.date_format))).format(date, time),
                ),
                "time" => output.push_str(
                    &MomentFormat::new(pattern.or(Some(&self.time_format))).format(date, time),
                ),
                _ => output.push_str(&rest[start..start + length + 2]),
            }
            rest = &rest[start + length + 2..];
        }
        output.push_str(rest);
        output
    }
}
