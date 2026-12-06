use jade_notes::domain::service::TemplateRenderer;
use jade_notes::domain::value_object::CalendarDate;

#[test]
fn fills_title_date_and_time_with_optional_formats() {
    // Arrange
    let template =
        "# {{title}}\n{{date}} {{time}} · {{date:dddd D}} · {{time:H[h]}} · {{other}} {{";
    let date = CalendarDate::parse("2026-12-06").expect("valid date");

    // Act
    let rendered = TemplateRenderer.render(template, "Diario", date, (9, 5));

    // Assert
    assert_eq!(
        rendered,
        "# Diario\n2026-12-06 09:05 · Sunday 6 · 9h · {{other}} {{"
    );
}
