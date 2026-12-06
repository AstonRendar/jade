use jade_notes::domain::model::{Cell, Summary};
use jade_notes::domain::service::ColumnSummary;

fn numbers() -> Vec<Cell> {
    vec![
        Cell::Number(4.0),
        Cell::Null,
        Cell::Number(1.0),
        Cell::Text("x".to_string()),
        Cell::Number(7.0),
        Cell::Number(4.0),
    ]
}

fn summarise(summary: Summary, cells: &[Cell]) -> Cell {
    ColumnSummary.apply(summary, cells)
}

#[test]
fn summarises_the_numbers_of_a_column() {
    // Arrange
    let cells = numbers();

    // Act
    let results = [
        Summary::Sum,
        Summary::Average,
        Summary::Min,
        Summary::Max,
        Summary::Range,
        Summary::Median,
        Summary::Stddev,
    ]
    .map(|summary| summarise(summary, &cells));

    // Assert
    assert_eq!(
        results,
        [
            Cell::Number(16.0),
            Cell::Number(4.0),
            Cell::Number(1.0),
            Cell::Number(7.0),
            Cell::Number(6.0),
            Cell::Number(4.0),
            Cell::Number(4.5_f64.sqrt()),
        ]
    );
}

#[test]
fn takes_the_median_of_an_even_count_as_the_middle_average() {
    // Arrange
    let cells = [1.0, 9.0, 3.0, 5.0].map(Cell::Number);

    // Act
    let median = summarise(Summary::Median, &cells);

    // Assert
    assert_eq!(median, Cell::Number(4.0));
}

#[test]
fn finds_the_earliest_and_latest_dates() {
    // Arrange
    let cells = [
        Cell::Date(300),
        Cell::Null,
        Cell::Date(100),
        Cell::Date(200),
    ];

    // Act
    let earliest = summarise(Summary::Earliest, &cells);
    let latest = summarise(Summary::Latest, &cells);

    // Assert
    assert_eq!(earliest, Cell::Date(100));
    assert_eq!(latest, Cell::Date(300));
}

#[test]
fn counts_checked_empty_filled_and_unique_values() {
    // Arrange
    let cells = [
        Cell::Boolean(true),
        Cell::Boolean(false),
        Cell::Boolean(true),
        Cell::Null,
        Cell::Text(String::new()),
        Cell::List(Vec::new()),
        Cell::Text("a".to_string()),
        Cell::Text("a".to_string()),
    ];

    // Act
    let results = [
        Summary::Checked,
        Summary::Unchecked,
        Summary::Empty,
        Summary::Filled,
        Summary::Unique,
    ]
    .map(|summary| summarise(summary, &cells));

    // Assert
    assert_eq!(results, [2.0, 1.0, 3.0, 5.0, 3.0].map(Cell::Number));
}

#[test]
fn has_no_result_without_values_of_the_right_type() {
    // Arrange
    let cells = [Cell::Text("x".to_string()), Cell::Null];

    // Act
    let results = [Summary::Sum, Summary::Average, Summary::Earliest]
        .map(|summary| summarise(summary, &cells));

    // Assert
    assert_eq!(results, [Cell::Number(0.0), Cell::Null, Cell::Null]);
}

#[test]
fn reads_summary_names_as_obsidian_writes_them() {
    // Arrange
    let names = ["Average", "Stddev", "Unique", "Nope"];

    // Act
    let summaries = names.map(Summary::from_name);

    // Assert
    assert_eq!(
        summaries,
        [
            Some(Summary::Average),
            Some(Summary::Stddev),
            Some(Summary::Unique),
            None
        ]
    );
}
