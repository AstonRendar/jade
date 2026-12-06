use jade_notes::domain::service::TemplateRenderer;
use jade_notes::domain::value_object::CalendarDate;

#[test]
fn fills_title_date_and_time_with_optional_formats() {
    // Arrange
    let template =
        "# {{title}}\n{{date}} {{time}} · {{date:dddd D}} · {{time:H[h]}} · {{other}} {{";
    let date = CalendarDate::parse("2026-12-06").expect("valid date");

    // Act
    let rendered = TemplateRenderer::default().render(template, "Diario", date, (9, 5));

    // Assert
    assert_eq!(
        rendered,
        "# Diario\n2026-12-06 09:05 · Sunday 6 · 9h · {{other}} {{"
    );
}

#[test]
fn uses_the_configured_formats_when_a_variable_has_none() {
    // Arrange
    let renderer = TemplateRenderer::new(Some("DD/MM/YYYY"), Some("H:mm"));
    let date = CalendarDate::parse("2026-12-06").expect("valid date");

    // Act
    let rendered = renderer.render("{{date}} {{time}} {{date:YYYY}}", "x", date, (9, 5));

    // Assert
    assert_eq!(rendered, "06/12/2026 9:05 2026");
}
