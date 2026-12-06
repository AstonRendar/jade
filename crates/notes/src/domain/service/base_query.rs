use std::cmp::Ordering;

use super::column_summary::ColumnSummary;
use super::expression_evaluator::{compare, ExpressionEvaluator, Scope, Value};
use crate::domain::model::{
    Base, BaseTable, BaseView, Cell, FileRecord, Filter, SortKey, Summary, TableColumn, TableRow,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct BaseQuery;

impl BaseQuery {
    pub fn run(
        &self,
        base: &Base,
        view: &BaseView,
        records: &[FileRecord],
        this: &FileRecord,
        now: i64,
    ) -> BaseTable {
        let mut rows: Vec<(SortValues<'_>, TableRow)> = records
            .iter()
            .filter_map(|record| {
                let scope = Scope {
                    file: record,
                    this,
                    formulas: &base.formulas,
                    now,
                };
                let included = [&base.filter, &view.filter]
                    .into_iter()
                    .flatten()
                    .all(|filter| matches(filter, &scope));
                included.then(|| row(view, &scope))
            })
            .collect();
        rows.sort_by(|(a, _), (b, _)| {
            let by_group = match (&view.group_by, &a.group, &b.group) {
                (Some(key), Some(a), Some(b)) => by_key(key, a, b),
                _ => Ordering::Equal,
            };
            by_group.then_with(|| by_sort_keys(view, &a.keys, &b.keys))
        });
        let total = rows.len();
        rows.truncate(view.limit.unwrap_or(total));
        let scope = Scope {
            file: this,
            this,
            formulas: &base.formulas,
            now,
        };
        let summaries = view
            .columns
            .iter()
            .enumerate()
            .map(|(index, column)| {
                let (_, name) = view.summaries.iter().find(|(key, _)| *key == column.key)?;
                let summary = summarise(base, name, &rows, index, &scope)?;
                Some((name.clone(), summary))
            })
            .collect();
        BaseTable {
            columns: view
                .columns
                .iter()
                .map(|column| TableColumn {
                    key: column.key.clone(),
                    display_name: base.display_name(&column.key).map(str::to_string),
                    width: view
                        .column_sizes
                        .iter()
                        .find(|(key, _)| *key == column.key)
                        .map(|(_, width)| *width),
                })
                .collect(),
            group_by: view.group_by.as_ref().map(|key| key.column.key.clone()),
            rows: rows.into_iter().map(|(_, row)| row).collect(),
            summaries,
            cards: view.cards,
            total,
        }
    }
}

struct SortValues<'a> {
    group: Option<Value<'a>>,
    keys: Vec<Value<'a>>,
    columns: Vec<Value<'a>>,
}

fn summarise<'a>(
    base: &Base,
    name: &str,
    rows: &[(SortValues<'a>, TableRow)],
    index: usize,
    scope: &Scope<'a>,
) -> Option<Cell> {
    if let Some((_, formula)) = base.summaries.iter().find(|(formula, _)| formula == name) {
        let values = rows
            .iter()
            .filter_map(|(values, _)| values.columns.get(index).cloned())
            .collect();
        let locals = vec![("values".to_string(), Value::List(values))];
        return Some(cell(
            ExpressionEvaluator.evaluate_with(formula, scope, locals),
        ));
    }
    let cells: Vec<Cell> = rows
        .iter()
        .filter_map(|(_, row)| row.cells.get(index).cloned())
        .collect();
    Summary::from_name(name).map(|summary| ColumnSummary.apply(summary, &cells))
}

fn row<'a>(view: &BaseView, scope: &Scope<'a>) -> (SortValues<'a>, TableRow) {
    let evaluate = |key: &SortKey| ExpressionEvaluator.evaluate(&key.column.expression, scope);
    let group = view.group_by.as_ref().map(evaluate);
    let keys = view.sort.iter().map(evaluate).collect();
    let columns: Vec<Value<'a>> = view
        .columns
        .iter()
        .map(|column| ExpressionEvaluator.evaluate(&column.expression, scope))
        .collect();
    let cells = columns.iter().cloned().map(cell).collect();
    (
        SortValues {
            group: group.clone(),
            keys,
            columns,
        },
        TableRow {
            path: scope.file.path().clone(),
            group: group.map(cell).unwrap_or(Cell::Null),
            image: view.image.as_ref().map_or(Cell::Null, |image| {
                cell(ExpressionEvaluator.evaluate(&image.expression, scope))
            }),
            cells,
        },
    )
}

fn by_sort_keys(view: &BaseView, a: &[Value<'_>], b: &[Value<'_>]) -> Ordering {
    view.sort
        .iter()
        .zip(a.iter().zip(b))
        .map(|(key, (a, b))| by_key(key, a, b))
        .find(|ordering| ordering.is_ne())
        .unwrap_or(Ordering::Equal)
}

fn by_key(key: &SortKey, a: &Value<'_>, b: &Value<'_>) -> Ordering {
    let ordering = match (a, b) {
        (Value::Null, Value::Null) => Ordering::Equal,
        (Value::Null, _) => return Ordering::Greater,
        (_, Value::Null) => return Ordering::Less,
        _ => compare(a, b).unwrap_or(Ordering::Equal),
    };
    if key.descending {
        ordering.reverse()
    } else {
        ordering
    }
}

fn matches(filter: &Filter, scope: &Scope<'_>) -> bool {
    match filter {
        Filter::All(filters) => filters.iter().all(|filter| matches(filter, scope)),
        Filter::Any(filters) => filters.iter().any(|filter| matches(filter, scope)),
        Filter::None(filters) => !filters.iter().any(|filter| matches(filter, scope)),
        Filter::Expression(expression) => {
            ExpressionEvaluator.evaluate(expression, scope).is_truthy()
        }
    }
}

fn cell(value: Value<'_>) -> Cell {
    match value {
        Value::Null => Cell::Null,
        Value::Boolean(flag) => Cell::Boolean(flag),
        Value::Number(number) => Cell::Number(number),
        Value::Text(text) => Cell::Text(text),
        Value::Date(milliseconds) => Cell::Date(milliseconds),
        Value::Duration(duration) => Cell::Number(duration.in_milliseconds() as f64),
        Value::List(items) => Cell::List(items.into_iter().map(cell).collect()),
        Value::Link { target, label } => Cell::Link { target, label },
        Value::File(record) => Cell::File(record.path().clone()),
        other @ (Value::Object(_) | Value::Regex { .. }) => Cell::Text(other.display()),
    }
}
