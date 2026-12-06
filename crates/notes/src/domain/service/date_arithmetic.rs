const DAY_MS: i64 = 86_400_000;
const UNITS: [(&str, i64); 7] = [
    ("y", 0),
    ("M", 0),
    ("w", 7 * DAY_MS),
    ("d", DAY_MS),
    ("h", 3_600_000),
    ("m", 60_000),
    ("s", 1000),
];

/// A span of calendar months plus a fixed number of milliseconds, as Bases durations are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Duration {
    pub months: i64,
    pub milliseconds: i64,
}

impl Duration {
    /// Reads `"1d"`, `"2 weeks"`, `"1y 2M 3d 4h"`… (`M` is months, `m` minutes).
    pub fn parse(text: &str) -> Option<Self> {
        let mut duration = Self {
            months: 0,
            milliseconds: 0,
        };
        let mut rest = text.trim();
        if rest.is_empty() {
            return None;
        }
        while !rest.is_empty() {
            let digits = rest
                .find(|character: char| !character.is_ascii_digit())
                .unwrap_or(rest.len());
            let amount: i64 = rest[..digits].parse().ok()?;
            let after = rest[digits..].trim_start();
            let word_end = after
                .find(|character: char| !character.is_alphabetic())
                .unwrap_or(after.len());
            duration.add(amount, unit(&after[..word_end])?);
            rest = after[word_end..].trim_start_matches([' ', ',']);
        }
        Some(duration)
    }

    pub fn in_milliseconds(&self) -> i64 {
        self.months * 30 * DAY_MS + self.milliseconds
    }

    pub fn negated(&self) -> Self {
        Self {
            months: -self.months,
            milliseconds: -self.milliseconds,
        }
    }

    fn add(&mut self, amount: i64, unit: &str) {
        match unit {
            "y" => self.months += amount * 12,
            "M" => self.months += amount,
            _ => {
                let length = UNITS
                    .iter()
                    .find(|(name, _)| *name == unit)
                    .map_or(0, |(_, length)| *length);
                self.milliseconds += amount * length;
            }
        }
    }
}

fn unit(word: &str) -> Option<&'static str> {
    if word == "M" || word == "m" || word == "s" {
        return UNITS
            .iter()
            .map(|(name, _)| *name)
            .find(|name| *name == word);
    }
    let lower = word.to_lowercase();
    match lower.strip_suffix('s').unwrap_or(&lower) {
        "y" | "year" => Some("y"),
        "month" => Some("M"),
        "w" | "week" => Some("w"),
        "d" | "day" => Some("d"),
        "h" | "hour" => Some("h"),
        "min" | "minute" => Some("m"),
        "sec" | "second" => Some("s"),
        _ => None,
    }
}

pub fn shift(milliseconds: i64, duration: Duration) -> i64 {
    let days = milliseconds.div_euclid(DAY_MS);
    let of_day = milliseconds.rem_euclid(DAY_MS);
    let (year, month, day) = civil_from_days(days);
    let months = year * 12 + (month - 1) + duration.months;
    let (year, month) = (months.div_euclid(12), months.rem_euclid(12) + 1);
    let day = day.min(days_in_month(year, month));
    days_from_civil(year, month, day) * DAY_MS + of_day + duration.milliseconds
}

/// Moment's relative wording: `"2 days ago"`, `"in 3 hours"`, `"a year ago"`.
pub fn relative(milliseconds: i64, now: i64) -> String {
    let elapsed = (now - milliseconds).abs() as f64 / 1000.0;
    let (seconds, minutes, hours) = (elapsed, elapsed / 60.0, elapsed / 3600.0);
    let days = hours / 24.0;
    let phrase = if seconds < 45.0 {
        "a few seconds".to_string()
    } else if minutes < 45.0 {
        amount(minutes.round().max(1.0), "a minute", "minutes")
    } else if hours < 22.0 {
        amount(hours.round().max(1.0), "an hour", "hours")
    } else if days < 26.0 {
        amount(days.round().max(1.0), "a day", "days")
    } else if days < 320.0 {
        amount((days / 30.4).round().max(1.0), "a month", "months")
    } else {
        amount((days / 365.25).round().max(1.0), "a year", "years")
    };
    if milliseconds <= now {
        format!("{phrase} ago")
    } else {
        format!("in {phrase}")
    }
}

fn amount(count: f64, one: &str, many: &str) -> String {
    if count <= 1.0 {
        one.to_string()
    } else {
        format!("{count} {many}")
    }
}

fn days_in_month(year: i64, month: i64) -> i64 {
    let next = if month == 12 {
        days_from_civil(year + 1, 1, 1)
    } else {
        days_from_civil(year, month + 1, 1)
    };
    next - days_from_civil(year, month, 1)
}

pub(super) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

pub(super) fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}
