use crate::domain::value_object::VaultPath;

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Null,
    Boolean(bool),
    Number(f64),
    Text(String),
    Date(i64),
    List(Vec<Cell>),
    Link {
        target: String,
        label: Option<String>,
    },
    File(VaultPath),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CardLayout {
    pub size: Option<u32>,
    pub fit_contain: bool,
    pub aspect_ratio: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumn {
    pub key: String,
    pub display_name: Option<String>,
    pub width: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableRow {
    pub path: VaultPath,
    pub group: Cell,
    pub image: Cell,
    pub cells: Vec<Cell>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BaseTable {
    pub columns: Vec<TableColumn>,
    pub group_by: Option<String>,
    pub rows: Vec<TableRow>,
    pub summaries: Vec<Option<(String, Cell)>>,
    pub cards: CardLayout,
    pub total: usize,
}
