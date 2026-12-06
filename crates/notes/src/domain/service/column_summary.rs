use std::collections::HashSet;

use crate::domain::model::{Cell, Summary};

#[derive(Debug, Clone, Copy, Default)]
pub struct ColumnSummary;

impl ColumnSummary {
    pub fn apply(&self, summary: Summary, cells: &[Cell]) -> Cell {
        let numbers = || -> Vec<f64> {
            cells
                .iter()
                .filter_map(|cell| match cell {
                    Cell::Number(number) => Some(*number),
                    _ => None,
                })
                .collect()
        };
        let dates = || {
            cells.iter().filter_map(|cell| match cell {
                Cell::Date(milliseconds) => Some(*milliseconds),
                _ => None,
            })
        };
        let count = |wanted: fn(&Cell) -> bool| {
            Cell::Number(cells.iter().filter(|cell| wanted(cell)).count() as f64)
        };
        match summary {
            Summary::Sum => Cell::Number(numbers().iter().sum()),
            Summary::Average => number(average(&numbers())),
            Summary::Min => number(numbers().into_iter().reduce(f64::min)),
            Summary::Max => number(numbers().into_iter().reduce(f64::max)),
            Summary::Range => {
                let values = numbers();
                let min = values.iter().copied().reduce(f64::min);
                let max = values.iter().copied().reduce(f64::max);
                number(min.zip(max).map(|(min, max)| max - min))
            }
            Summary::Median => number(median(numbers())),
            Summary::Stddev => {
                let values = numbers();
                number(average(&values).map(|mean| {
                    let squares: Vec<f64> =
                        values.iter().map(|value| (value - mean).powi(2)).collect();
                    average(&squares).unwrap_or_default().sqrt()
                }))
            }
            Summary::Earliest => dates().min().map_or(Cell::Null, Cell::Date),
            Summary::Latest => dates().max().map_or(Cell::Null, Cell::Date),
            Summary::Checked => count(|cell| matches!(cell, Cell::Boolean(true))),
            Summary::Unchecked => count(|cell| matches!(cell, Cell::Boolean(false))),
            Summary::Empty => count(is_empty),
            Summary::Filled => count(|cell| !is_empty(cell)),
            Summary::Unique => Cell::Number(
                cells
                    .iter()
                    .filter(|cell| !is_empty(cell))
                    .map(|cell| format!("{cell:?}"))
                    .collect::<HashSet<_>>()
                    .len() as f64,
            ),
        }
    }
}

fn number(value: Option<f64>) -> Cell {
    value.map_or(Cell::Null, Cell::Number)
}

fn average(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    match values.len() {
        0 => None,
        length if length % 2 == 0 => Some((values[middle - 1] + values[middle]) / 2.0),
        _ => Some(values[middle]),
    }
}

fn is_empty(cell: &Cell) -> bool {
    match cell {
        Cell::Null => true,
        Cell::Text(text) => text.is_empty(),
        Cell::List(items) => items.is_empty(),
        _ => false,
    }
}
