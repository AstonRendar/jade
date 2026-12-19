use jade_notes::application::find_outgoing_mentions::OutgoingMention;
use jade_notes::application::follow_link::FollowedLink;
use jade_notes::application::list_properties::PropertySummary;
use jade_notes::application::list_tags::TagSummary;
use jade_notes::application::list_workspaces::WorkspaceList;
use jade_notes::application::open_vault::VaultInfo;
use jade_notes::application::query_base::QueryBaseResponse;
use jade_notes::application::read_appearance::AppearanceSettings;
use jade_notes::application::read_canvas::CanvasContent;
use jade_notes::application::read_hotkeys::CommandHotkeys;
use jade_notes::application::read_properties::NoteProperties;
use jade_notes::application::resolve_files::ResolvedFile;
use jade_notes::application::resolve_links::ResolvedLink;
use jade_notes::application::save_attachment::SavedAttachment;
use jade_notes::application::save_canvas::{CanvasEdgeRequest, CanvasNodeRequest};
use jade_notes::application::save_workspace::WorkspacePaneRequest;
use jade_notes::application::search_notes::SearchOrder;
use jade_notes::application::set_hotkeys::HotkeyRequest;
use jade_notes::domain::model::{Bookmark, Snapshot};
use jade_notes::domain::model::{CanvasEdge, CanvasNode, CanvasNodeKind};
use jade_notes::domain::model::{
    Cell, EntryKind, FilterSettings, SortSetting, TableColumn, TableRow, VaultEntry, ViewEdit,
    ViewSettings,
};
use jade_notes::domain::model::{SplitDirection, WorkspaceLayout};
use jade_notes::domain::service::{Backlink, LinkGraph, Mention, SearchHit};
use jade_notes::domain::value_object::{
    Data, EditorSettings, FilesAndLinks, Hotkey, NewFileLocation, PropertyType,
};
use jade_preferences::domain::model::Preferences;
use jade_sync::application::get_repository_status::RepositoryState;
use jade_sync::application::list_branches::BranchList;
use jade_sync::application::synchronize_vault::SyncReport;
use jade_sync::domain::port::Revision;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VaultView {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum EntryKindView {
    Folder,
    Note,
    File,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EntryView {
    pub path: String,
    pub kind: EntryKindView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SearchHitView {
    pub path: String,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BacklinkView {
    pub source: String,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GraphView {
    pub nodes: Vec<GraphNodeView>,
    pub links: Vec<[usize; 2]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GraphNodeView {
    pub id: String,
    pub resolved: bool,
}

impl From<LinkGraph> for GraphView {
    fn from(graph: LinkGraph) -> Self {
        Self {
            nodes: graph
                .nodes
                .into_iter()
                .map(|node| GraphNodeView {
                    id: node.id,
                    resolved: node.resolved,
                })
                .collect(),
            links: graph
                .links
                .into_iter()
                .map(|link| [link.source, link.target])
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MentionView {
    pub source: String,
    pub line: usize,
    pub start: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResolvedLinkView {
    pub target: String,
    pub path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TemplateInsertionView {
    pub template: String,
    pub note: String,
    pub content: String,
    pub at: u32,
    pub date: String,
    pub hour: u32,
    pub minute: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct InsertedTemplateView {
    pub content: String,
    pub cursor: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FollowedLinkView {
    pub path: String,
    pub created: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RepositoryStatusView {
    pub is_repository: bool,
    pub branch: Option<String>,
    pub remote: Option<String>,
    pub pending_changes: usize,
    pub ahead: usize,
    pub behind: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConflictCopyView {
    pub original: String,
    pub copy: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SyncReportView {
    pub committed: bool,
    pub changed_paths: Vec<String>,
    pub conflict_copies: Vec<ConflictCopyView>,
    pub pushed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RevisionView {
    pub id: String,
    pub summary: String,
    pub author: String,
    pub epoch_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PreferencesView {
    pub locale: Option<String>,
    pub theme: String,
    pub auto_sync_minutes: u32,
    pub recent_vaults: Vec<String>,
    pub recent_commands: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ChangedPathsView {
    pub paths: Vec<String>,
}

impl From<VaultInfo> for VaultView {
    fn from(info: VaultInfo) -> Self {
        Self {
            path: info.root.as_path().display().to_string(),
            name: info.name,
        }
    }
}

impl From<VaultEntry> for EntryView {
    fn from(entry: VaultEntry) -> Self {
        Self {
            path: entry.path.as_str().to_string(),
            kind: match entry.kind {
                EntryKind::Folder => EntryKindView::Folder,
                EntryKind::Note => EntryKindView::Note,
                EntryKind::File => EntryKindView::File,
            },
        }
    }
}

impl From<SearchHit> for SearchHitView {
    fn from(hit: SearchHit) -> Self {
        Self {
            path: hit.path.as_str().to_string(),
            line: hit.line,
            text: hit.text,
        }
    }
}

impl From<Backlink> for BacklinkView {
    fn from(backlink: Backlink) -> Self {
        Self {
            source: backlink.source.as_str().to_string(),
            line: backlink.line,
            text: backlink.text,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OutgoingMentionView {
    pub target: String,
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub link: String,
}

impl OutgoingMentionView {
    pub fn new(outgoing: OutgoingMention, content: &str) -> Self {
        let utf16 = |offset: usize| content[..offset].encode_utf16().count();
        Self {
            target: outgoing.target.as_str().to_string(),
            start: utf16(outgoing.mention.span.start),
            end: utf16(outgoing.mention.span.end),
            text: outgoing.text,
            link: outgoing.link,
        }
    }
}

impl From<Mention> for MentionView {
    fn from(mention: Mention) -> Self {
        Self {
            source: mention.source.as_str().to_string(),
            line: mention.line,
            start: mention.span.start,
            text: mention.text,
        }
    }
}

impl From<ResolvedLink> for ResolvedLinkView {
    fn from(link: ResolvedLink) -> Self {
        Self {
            path: link.note.map(|note| note.as_str().to_string()),
            target: link.target,
        }
    }
}

impl From<FollowedLink> for FollowedLinkView {
    fn from(link: FollowedLink) -> Self {
        Self {
            path: link.note.as_str().to_string(),
            created: link.created,
        }
    }
}

impl From<RepositoryState> for RepositoryStatusView {
    fn from(state: RepositoryState) -> Self {
        match state {
            RepositoryState::NotARepository => Self {
                is_repository: false,
                branch: None,
                remote: None,
                pending_changes: 0,
                ahead: 0,
                behind: 0,
            },
            RepositoryState::Ready(status) => Self {
                is_repository: true,
                branch: Some(status.branch.as_str().to_string()),
                remote: status.remote.map(|remote| remote.as_str().to_string()),
                pending_changes: status.pending_changes,
                ahead: status.ahead,
                behind: status.behind,
            },
        }
    }
}

impl From<SyncReport> for SyncReportView {
    fn from(report: SyncReport) -> Self {
        Self {
            committed: report.committed.is_some(),
            changed_paths: report
                .changed_paths
                .iter()
                .map(|path| path.as_str().to_string())
                .collect(),
            conflict_copies: report
                .conflict_copies
                .iter()
                .map(|conflict| ConflictCopyView {
                    original: conflict.original.as_str().to_string(),
                    copy: conflict.copy.as_str().to_string(),
                })
                .collect(),
            pushed: report.pushed,
        }
    }
}

impl From<Revision> for RevisionView {
    fn from(revision: Revision) -> Self {
        Self {
            id: revision.id.as_str().to_string(),
            summary: revision.summary,
            author: revision.author,
            epoch_seconds: revision.epoch_seconds,
        }
    }
}

impl From<Preferences> for PreferencesView {
    fn from(preferences: Preferences) -> Self {
        Self {
            locale: preferences
                .locale()
                .map(|locale| locale.as_str().to_string()),
            theme: preferences.theme().as_str().to_string(),
            auto_sync_minutes: preferences.auto_sync_minutes().value(),
            recent_vaults: preferences.recent_vaults().paths().to_vec(),
            recent_commands: preferences.recent_commands().ids().to_vec(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "type")]
#[ts(export)]
pub enum CellView {
    Null,
    Boolean {
        value: bool,
    },
    Number {
        value: f64,
    },
    Text {
        value: String,
    },
    Date {
        milliseconds: f64,
    },
    List {
        items: Vec<CellView>,
    },
    Link {
        target: String,
        label: Option<String>,
    },
    File {
        path: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BaseViewSummaryView {
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BaseColumnView {
    pub key: String,
    pub display_name: Option<String>,
    pub width: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BaseRowView {
    pub path: String,
    pub group: CellView,
    pub image: CellView,
    pub cells: Vec<CellView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BaseCardsView {
    pub size: Option<u32>,
    pub fit_contain: bool,
    pub aspect_ratio: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BaseSummaryView {
    pub name: String,
    pub value: CellView,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BaseTableView {
    pub views: Vec<BaseViewSummaryView>,
    pub view: u32,
    pub settings: ViewSettingsView,
    pub columns: Vec<BaseColumnView>,
    pub group_by: Option<String>,
    pub rows: Vec<BaseRowView>,
    pub summaries: Vec<Option<BaseSummaryView>>,
    pub cards: BaseCardsView,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SortSettingView {
    pub property: String,
    pub descending: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "type")]
#[ts(export)]
pub enum FilterSettingsView {
    None,
    All { conditions: Vec<String> },
    Any { conditions: Vec<String> },
    Complex,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ViewSettingsView {
    pub kind: String,
    pub name: String,
    pub order: Vec<String>,
    pub sort: Vec<SortSettingView>,
    pub filters: FilterSettingsView,
    pub group_by: Option<SortSettingView>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "type")]
#[ts(export)]
pub enum ViewEditView {
    Configure { settings: ViewSettingsView },
    Add { settings: ViewSettingsView },
    Duplicate { name: String },
    Delete,
}

impl From<SortSetting> for SortSettingView {
    fn from(setting: SortSetting) -> Self {
        Self {
            property: setting.property,
            descending: setting.descending,
        }
    }
}

impl From<SortSettingView> for SortSetting {
    fn from(setting: SortSettingView) -> Self {
        Self {
            property: setting.property,
            descending: setting.descending,
        }
    }
}

impl From<ViewSettings> for ViewSettingsView {
    fn from(settings: ViewSettings) -> Self {
        Self {
            kind: settings.kind,
            name: settings.name,
            order: settings.order,
            sort: settings
                .sort
                .into_iter()
                .map(SortSettingView::from)
                .collect(),
            filters: match settings.filters {
                FilterSettings::None => FilterSettingsView::None,
                FilterSettings::All(conditions) => FilterSettingsView::All { conditions },
                FilterSettings::Any(conditions) => FilterSettingsView::Any { conditions },
                FilterSettings::Complex => FilterSettingsView::Complex,
            },
            group_by: settings.group_by.map(SortSettingView::from),
            limit: settings
                .limit
                .map(|limit| u32::try_from(limit).unwrap_or(u32::MAX)),
        }
    }
}

impl From<ViewSettingsView> for ViewSettings {
    fn from(settings: ViewSettingsView) -> Self {
        Self {
            kind: settings.kind,
            name: settings.name,
            order: settings.order,
            sort: settings.sort.into_iter().map(SortSetting::from).collect(),
            filters: match settings.filters {
                FilterSettingsView::None => FilterSettings::None,
                FilterSettingsView::All { conditions } => FilterSettings::All(conditions),
                FilterSettingsView::Any { conditions } => FilterSettings::Any(conditions),
                FilterSettingsView::Complex => FilterSettings::Complex,
            },
            group_by: settings.group_by.map(SortSetting::from),
            limit: settings.limit.map(|limit| limit as usize),
        }
    }
}

impl From<ViewEditView> for ViewEdit {
    fn from(edit: ViewEditView) -> Self {
        match edit {
            ViewEditView::Configure { settings } => Self::Configure(settings.into()),
            ViewEditView::Add { settings } => Self::Add(settings.into()),
            ViewEditView::Duplicate { name } => Self::Duplicate(name),
            ViewEditView::Delete => Self::Delete,
        }
    }
}

impl From<Cell> for CellView {
    fn from(cell: Cell) -> Self {
        match cell {
            Cell::Null => Self::Null,
            Cell::Boolean(value) => Self::Boolean { value },
            Cell::Number(value) => Self::Number { value },
            Cell::Text(value) => Self::Text { value },
            Cell::Date(milliseconds) => Self::Date {
                milliseconds: milliseconds as f64,
            },
            Cell::List(items) => Self::List {
                items: items.into_iter().map(Self::from).collect(),
            },
            Cell::Link { target, label } => Self::Link { target, label },
            Cell::File(path) => Self::File {
                path: path.as_str().to_string(),
            },
        }
    }
}

impl From<TableColumn> for BaseColumnView {
    fn from(column: TableColumn) -> Self {
        Self {
            key: column.key,
            display_name: column.display_name,
            width: column.width,
        }
    }
}

impl From<TableRow> for BaseRowView {
    fn from(row: TableRow) -> Self {
        Self {
            path: row.path.as_str().to_string(),
            group: CellView::from(row.group),
            image: CellView::from(row.image),
            cells: row.cells.into_iter().map(CellView::from).collect(),
        }
    }
}

impl From<QueryBaseResponse> for BaseTableView {
    fn from(response: QueryBaseResponse) -> Self {
        Self {
            views: response
                .views
                .into_iter()
                .map(|view| BaseViewSummaryView {
                    name: view.name,
                    kind: view.kind,
                })
                .collect(),
            view: u32::try_from(response.view).unwrap_or(u32::MAX),
            settings: ViewSettingsView::from(response.settings),
            columns: response
                .table
                .columns
                .into_iter()
                .map(BaseColumnView::from)
                .collect(),
            rows: response
                .table
                .rows
                .into_iter()
                .map(BaseRowView::from)
                .collect(),
            group_by: response.table.group_by,
            cards: BaseCardsView {
                size: response.table.cards.size,
                fit_contain: response.table.cards.fit_contain,
                aspect_ratio: response.table.cards.aspect_ratio,
            },
            summaries: response
                .table
                .summaries
                .into_iter()
                .map(|summary| {
                    summary.map(|(name, value)| BaseSummaryView {
                        name,
                        value: CellView::from(value),
                    })
                })
                .collect(),
            total: u32::try_from(response.table.total).unwrap_or(u32::MAX),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "type")]
#[ts(export)]
pub enum PropertyValueView {
    Null,
    Boolean { value: bool },
    Number { value: f64 },
    Text { value: String },
    List { items: Vec<PropertyValueView> },
    Map { entries: Vec<PropertyView> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PropertyView {
    pub key: String,
    pub value: PropertyValueView,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NotePropertiesView {
    pub properties: Vec<PropertyView>,
    pub body_start: u32,
    pub valid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PropertyTypeView {
    Text,
    List,
    Number,
    Checkbox,
    Date,
    DateTime,
    Tags,
    Aliases,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BookmarkView {
    pub kind: String,
    pub title: Option<String>,
    pub path: Option<String>,
    pub subpath: Option<String>,
    pub query: Option<String>,
    pub items: Vec<BookmarkView>,
}

impl From<Bookmark> for BookmarkView {
    fn from(bookmark: Bookmark) -> Self {
        Self {
            kind: bookmark.kind,
            title: bookmark.title,
            path: bookmark.path,
            subpath: bookmark.subpath,
            query: bookmark.query,
            items: bookmark.items.into_iter().map(Self::from).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum EmbeddedBaseView {
    File(String),
    Code(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WorkspaceListView {
    pub names: Vec<String>,
    pub active: Option<String>,
}

impl From<WorkspaceList> for WorkspaceListView {
    fn from(list: WorkspaceList) -> Self {
        Self {
            names: list.names,
            active: list.active,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WorkspacePaneView {
    pub tabs: Vec<String>,
    pub selected: Option<String>,
    pub stacked: bool,
}

/// The panes of the main area; `direction` is `row` (side by side) or `column`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WorkspaceLayoutView {
    pub panes: Vec<WorkspacePaneView>,
    pub direction: String,
    pub active: u32,
}

impl From<WorkspaceLayout> for WorkspaceLayoutView {
    fn from(layout: WorkspaceLayout) -> Self {
        Self {
            panes: layout
                .panes
                .into_iter()
                .map(|pane| WorkspacePaneView {
                    tabs: pane.tabs,
                    selected: pane.selected,
                    stacked: pane.stacked,
                })
                .collect(),
            direction: match layout.direction {
                SplitDirection::Row => "row",
                SplitDirection::Column => "column",
            }
            .to_string(),
            active: u32::try_from(layout.active).unwrap_or(0),
        }
    }
}

impl From<WorkspacePaneView> for WorkspacePaneRequest {
    fn from(pane: WorkspacePaneView) -> Self {
        Self {
            tabs: pane.tabs,
            selected: pane.selected,
            stacked: pane.stacked,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NewBookmarkView {
    pub group: Vec<u32>,
    pub kind: String,
    pub target: String,
    pub subpath: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TagView {
    pub name: String,
    pub count: u32,
}

impl From<TagSummary> for TagView {
    fn from(summary: TagSummary) -> Self {
        Self {
            name: summary.name,
            count: u32::try_from(summary.count).unwrap_or(u32::MAX),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PropertySummaryView {
    pub name: String,
    pub kind: PropertyTypeView,
    pub count: u32,
    pub values: Vec<String>,
}

impl From<Data> for PropertyValueView {
    fn from(data: Data) -> Self {
        match data {
            Data::Null => Self::Null,
            Data::Boolean(value) => Self::Boolean { value },
            Data::Number(value) => Self::Number { value },
            Data::Text(value) => Self::Text { value },
            Data::List(items) => Self::List {
                items: items.into_iter().map(Self::from).collect(),
            },
            Data::Map(entries) => Self::Map {
                entries: entries.into_iter().map(PropertyView::from).collect(),
            },
        }
    }
}

impl From<PropertyValueView> for Data {
    fn from(value: PropertyValueView) -> Self {
        match value {
            PropertyValueView::Null => Self::Null,
            PropertyValueView::Boolean { value } => Self::Boolean(value),
            PropertyValueView::Number { value } => Self::Number(value),
            PropertyValueView::Text { value } => Self::Text(value),
            PropertyValueView::List { items } => {
                Self::List(items.into_iter().map(Self::from).collect())
            }
            PropertyValueView::Map { entries } => Self::Map(
                entries
                    .into_iter()
                    .map(|property| (property.key, Self::from(property.value)))
                    .collect(),
            ),
        }
    }
}

impl From<(String, Data)> for PropertyView {
    fn from((key, value): (String, Data)) -> Self {
        Self {
            key,
            value: PropertyValueView::from(value),
        }
    }
}

impl NotePropertiesView {
    pub fn new(properties: NoteProperties, content: &str) -> Self {
        let prefix = content.get(..properties.body_start).unwrap_or_default();
        Self {
            properties: properties
                .properties
                .into_iter()
                .map(PropertyView::from)
                .collect(),
            body_start: u32::try_from(prefix.encode_utf16().count()).unwrap_or(u32::MAX),
            valid: properties.valid,
        }
    }
}

impl From<PropertyType> for PropertyTypeView {
    fn from(kind: PropertyType) -> Self {
        match kind {
            PropertyType::Text => Self::Text,
            PropertyType::List => Self::List,
            PropertyType::Number => Self::Number,
            PropertyType::Checkbox => Self::Checkbox,
            PropertyType::Date => Self::Date,
            PropertyType::DateTime => Self::DateTime,
            PropertyType::Tags => Self::Tags,
            PropertyType::Aliases => Self::Aliases,
        }
    }
}

impl From<PropertySummary> for PropertySummaryView {
    fn from(summary: PropertySummary) -> Self {
        Self {
            name: summary.name,
            kind: PropertyTypeView::from(summary.kind),
            count: u32::try_from(summary.count).unwrap_or(u32::MAX),
            values: summary.values,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BranchListView {
    pub current: String,
    pub branches: Vec<String>,
}

impl From<BranchList> for BranchListView {
    fn from(list: BranchList) -> Self {
        Self {
            current: list.current.as_str().to_string(),
            branches: list
                .branches
                .iter()
                .map(|branch| branch.as_str().to_string())
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AttachmentView {
    pub path: String,
    pub link: String,
}

impl From<ResolvedFile> for ResolvedLinkView {
    fn from(file: ResolvedFile) -> Self {
        Self {
            path: file.path.map(|path| path.as_str().to_string()),
            target: file.target,
        }
    }
}

impl From<SavedAttachment> for AttachmentView {
    fn from(saved: SavedAttachment) -> Self {
        Self {
            path: saved.path.as_str().to_string(),
            link: saved.link,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SearchOrderView {
    FileName,
    FileNameReverse,
    ModifiedNewest,
    ModifiedOldest,
    CreatedNewest,
    CreatedOldest,
}

impl From<SearchOrderView> for SearchOrder {
    fn from(order: SearchOrderView) -> Self {
        match order {
            SearchOrderView::FileName => Self::FileName,
            SearchOrderView::FileNameReverse => Self::FileNameReverse,
            SearchOrderView::ModifiedNewest => Self::ModifiedNewest,
            SearchOrderView::ModifiedOldest => Self::ModifiedOldest,
            SearchOrderView::CreatedNewest => Self::CreatedNewest,
            SearchOrderView::CreatedOldest => Self::CreatedOldest,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SnapshotView {
    pub path: String,
    pub taken_at: i64,
}

impl From<Snapshot> for SnapshotView {
    fn from(snapshot: Snapshot) -> Self {
        Self {
            path: snapshot.path().as_str().to_string(),
            taken_at: snapshot.taken_at(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EditorSettingsView {
    pub spellcheck: bool,
    pub vim_mode: bool,
    pub live_preview: bool,
}

impl From<EditorSettings> for EditorSettingsView {
    fn from(settings: EditorSettings) -> Self {
        Self {
            spellcheck: settings.spellcheck(),
            vim_mode: settings.vim_mode(),
            live_preview: settings.live_preview(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HotkeyView {
    pub modifiers: Vec<String>,
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CommandHotkeysView {
    pub command: String,
    pub hotkeys: Vec<HotkeyView>,
}

impl From<&Hotkey> for HotkeyView {
    fn from(hotkey: &Hotkey) -> Self {
        Self {
            modifiers: hotkey
                .modifiers()
                .iter()
                .map(|modifier| modifier.name().to_string())
                .collect(),
            key: hotkey.key().to_string(),
        }
    }
}

impl From<CommandHotkeys> for CommandHotkeysView {
    fn from(command: CommandHotkeys) -> Self {
        Self {
            hotkeys: command.hotkeys.iter().map(HotkeyView::from).collect(),
            command: command.command,
        }
    }
}

impl From<HotkeyView> for HotkeyRequest {
    fn from(view: HotkeyView) -> Self {
        Self {
            modifiers: view.modifiers,
            key: view.key,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppearanceView {
    pub font_size: u32,
    pub accent_color: String,
    pub text_font: String,
    pub monospace_font: String,
    pub interface_font: String,
    pub enabled_snippets: Vec<String>,
    /// The CSS snippets in `.obsidian/snippets`; ignored when saving.
    pub snippets: Vec<String>,
}

impl From<AppearanceSettings> for AppearanceView {
    fn from(settings: AppearanceSettings) -> Self {
        let appearance = settings.appearance;
        Self {
            font_size: appearance.font_size(),
            accent_color: appearance.accent_color().unwrap_or_default().to_string(),
            text_font: appearance.text_font().to_string(),
            monospace_font: appearance.monospace_font().to_string(),
            interface_font: appearance.interface_font().to_string(),
            enabled_snippets: appearance.enabled_snippets().to_vec(),
            snippets: settings.snippets,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FilesAndLinksView {
    pub new_file_location: String,
    pub new_file_folder: String,
    pub link_format: String,
    pub markdown_links: bool,
    pub attachment_folder: String,
    pub excluded: Vec<String>,
    pub trash: String,
}

impl From<FilesAndLinks> for FilesAndLinksView {
    fn from(files: FilesAndLinks) -> Self {
        let location = files.new_file_location();
        Self {
            new_file_location: location.key().to_string(),
            new_file_folder: match location {
                NewFileLocation::Folder(folder) => folder.as_str().to_string(),
                _ => String::new(),
            },
            link_format: files.link_format().key().to_string(),
            markdown_links: files.markdown_links(),
            attachment_folder: files.attachment_folder().to_string(),
            excluded: files.excluded().to_vec(),
            trash: files.trash().key().to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CanvasView {
    pub nodes: Vec<CanvasNodeView>,
    pub edges: Vec<CanvasEdgeView>,
}

/// A card: `kind` is `text`, `file`, `link` or `group`; only the fields of its kind are set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CanvasNodeView {
    pub id: String,
    pub kind: String,
    pub text: Option<String>,
    pub file: Option<String>,
    pub subpath: Option<String>,
    pub url: Option<String>,
    pub label: Option<String>,
    #[ts(type = "number")]
    pub x: i64,
    #[ts(type = "number")]
    pub y: i64,
    #[ts(type = "number")]
    pub width: i64,
    #[ts(type = "number")]
    pub height: i64,
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CanvasEdgeView {
    pub id: String,
    pub from_node: String,
    pub from_side: Option<String>,
    pub to_node: String,
    pub to_side: Option<String>,
    pub label: Option<String>,
    pub color: Option<String>,
}

impl From<CanvasContent> for CanvasView {
    fn from(canvas: CanvasContent) -> Self {
        Self {
            nodes: canvas.nodes.into_iter().map(CanvasNodeView::from).collect(),
            edges: canvas.edges.into_iter().map(CanvasEdgeView::from).collect(),
        }
    }
}

impl From<CanvasNode> for CanvasNodeView {
    fn from(node: CanvasNode) -> Self {
        let mut view = Self {
            id: node.id,
            kind: String::new(),
            text: None,
            file: None,
            subpath: None,
            url: None,
            label: None,
            x: node.x,
            y: node.y,
            width: node.width,
            height: node.height,
            color: node.color,
        };
        match node.kind {
            CanvasNodeKind::Text { text } => {
                view.kind = "text".to_string();
                view.text = Some(text);
            }
            CanvasNodeKind::File { file, subpath } => {
                view.kind = "file".to_string();
                view.file = Some(file);
                view.subpath = subpath;
            }
            CanvasNodeKind::Link { url } => {
                view.kind = "link".to_string();
                view.url = Some(url);
            }
            CanvasNodeKind::Group { label } => {
                view.kind = "group".to_string();
                view.label = label;
            }
        }
        view
    }
}

impl From<CanvasEdge> for CanvasEdgeView {
    fn from(edge: CanvasEdge) -> Self {
        Self {
            id: edge.id,
            from_node: edge.from_node,
            from_side: edge.from_side,
            to_node: edge.to_node,
            to_side: edge.to_side,
            label: edge.label,
            color: edge.color,
        }
    }
}

impl From<CanvasNodeView> for CanvasNodeRequest {
    fn from(view: CanvasNodeView) -> Self {
        Self {
            id: view.id,
            kind: view.kind,
            text: view.text,
            file: view.file,
            subpath: view.subpath,
            url: view.url,
            label: view.label,
            x: view.x,
            y: view.y,
            width: view.width,
            height: view.height,
            color: view.color,
        }
    }
}

impl From<CanvasEdgeView> for CanvasEdgeRequest {
    fn from(view: CanvasEdgeView) -> Self {
        Self {
            id: view.id,
            from_node: view.from_node,
            from_side: view.from_side,
            to_node: view.to_node,
            to_side: view.to_side,
            label: view.label,
            color: view.color,
        }
    }
}
