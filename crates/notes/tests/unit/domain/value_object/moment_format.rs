use jade_notes::domain::value_object::{CalendarDate, InvalidDateError, MomentFormat};

fn date(raw: &str) -> CalendarDate {
    CalendarDate::parse(raw).expect("valid date")
}

#[test]
fn formats_dates_like_obsidian_with_escaped_text() {
    // Arrange
    let formats = [
        None,
        Some("DD/MM/YY"),
        Some("YYYY/MMMM/[Semana] D, dddd"),
        Some("ddd D MMM YYYY HH:mm"),
    ];

    // Act
    let formatted =
        formats.map(|format| MomentFormat::new(format).format(date("2026-12-06"), (9, 5)));

    // Assert
    assert_eq!(
        formatted,
        [
            "2026-12-06",
            "06/12/26",
            "2026/December/Semana 6, Sunday",
            "Sun 6 Dec 2026 09:05"
        ]
    );
}

#[test]
fn knows_the_weekday_of_any_date() {
    // Arrange
    let dates = ["2024-02-29", "2000-01-01", "1999-12-31"];

    // Act
    let weekdays = dates.map(|raw| date(raw).weekday_name());

    // Assert
    assert_eq!(weekdays, ["Thursday", "Saturday", "Friday"]);
}

#[test]
fn rejects_impossible_dates() {
    // Arrange
    let raws = ["2026-02-29", "2026-13-01", "hoy"];

    // Act
    let results = raws.map(CalendarDate::parse);

    // Assert
    assert_eq!(results.map(|result| result.is_err()), [true, true, true]);
    assert_eq!(
        CalendarDate::parse("hoy"),
        Err(InvalidDateError("hoy".to_string()))
    );
}
