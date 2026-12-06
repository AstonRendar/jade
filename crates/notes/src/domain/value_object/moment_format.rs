use super::CalendarDate;

const DEFAULT_FORMAT: &str = "YYYY-MM-DD";
const TOKENS: [&str; 14] = [
    "YYYY", "YY", "MMMM", "MMM", "MM", "M", "DD", "D", "dddd", "ddd", "HH", "H", "mm", "m",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MomentFormat(String);

impl MomentFormat {
    pub fn new(pattern: Option<&str>) -> Self {
        Self(
            pattern
                .map(str::trim)
                .filter(|pattern| !pattern.is_empty())
                .unwrap_or(DEFAULT_FORMAT)
                .to_string(),
        )
    }

    pub fn format(&self, date: CalendarDate, time: (u32, u32)) -> String {
        let mut output = String::new();
        let mut rest = self.0.as_str();
        while let Some(character) = rest.chars().next() {
            if character == '[' {
                if let Some(end) = rest.find(']') {
                    output.push_str(&rest[1..end]);
                    rest = &rest[end + 1..];
                    continue;
                }
            }
            match TOKENS.iter().find(|token| rest.starts_with(*token)) {
                Some(token) => {
                    output.push_str(&value(token, date, time));
                    rest = &rest[token.len()..];
                }
                None => {
                    output.push(character);
                    rest = &rest[character.len_utf8()..];
                }
            }
        }
        output
    }
}

fn value(token: &str, date: CalendarDate, (hour, minute): (u32, u32)) -> String {
    match token {
        "YYYY" => format!("{:04}", date.year()),
        "YY" => format!("{:02}", date.year().rem_euclid(100)),
        "MMMM" => date.month_name().to_string(),
        "MMM" => date.month_name()[..3].to_string(),
        "MM" => format!("{:02}", date.month()),
        "M" => date.month().to_string(),
        "DD" => format!("{:02}", date.day()),
        "D" => date.day().to_string(),
        "dddd" => date.weekday_name().to_string(),
        "ddd" => date.weekday_name()[..3].to_string(),
        "HH" => format!("{hour:02}"),
        "H" => hour.to_string(),
        "mm" => format!("{minute:02}"),
        _ => minute.to_string(),
    }
}
