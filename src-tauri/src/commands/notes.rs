use std::sync::Arc;

use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, State};

use super::{blocking, expose_vault_files, percent_decode, AppJade};
use crate::errors::ErrorView;
use crate::view_models::{
    AppearanceView, AttachmentView, BacklinkView, BaseTableView, BookmarkView, CanvasView,
    CommandHotkeysView, EditorSettingsView, EmbeddedBaseView, EntryView, FilesAndLinksView,
    FollowedLinkView, GraphView, HotkeyView, InsertedTemplateView, MentionView, NewBookmarkView,
    NotePropertiesView, OutgoingMentionView, PreferencesView, PropertySummaryView,
    PropertyValueView, PropertyView, ResolvedLinkView, SearchHitView, SearchOrderView,
    SnapshotView, TagView, TemplateInsertionView, VaultView, ViewEditView, WorkspaceLayoutView,
    WorkspaceListView,
};
use crate::watcher::VaultWatcher;

#[tauri::command]
pub async fn notes_open_vault(
    app: AppHandle,
    jade: State<'_, Arc<AppJade>>,
    watcher: State<'_, VaultWatcher>,
    path: String,
) -> Result<VaultView, ErrorView> {
    let root = path.clone();
    let vault = blocking(&jade, move |jade| jade.open_vault(&path)).await?;
    expose_vault_files(&app, &root)?;
    watcher.watch(app, &root)?;
    Ok(vault)
}

#[tauri::command]
pub async fn notes_create_vault(
    app: AppHandle,
    jade: State<'_, Arc<AppJade>>,
    watcher: State<'_, VaultWatcher>,
    parent: String,
    name: String,
) -> Result<VaultView, ErrorView> {
    let vault = blocking(&jade, move |jade| jade.create_vault(&parent, &name)).await?;
    expose_vault_files(&app, &vault.path)?;
    watcher.watch(app, &vault.path)?;
    Ok(vault)
}

#[tauri::command]
pub async fn notes_list_entries(
    jade: State<'_, Arc<AppJade>>,
) -> Result<Vec<EntryView>, ErrorView> {
    blocking(&jade, |jade| jade.list_entries()).await
}

#[tauri::command]
pub async fn notes_read_note(
    jade: State<'_, Arc<AppJade>>,
    path: String,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.read_note(&path)).await
}

#[tauri::command]
pub async fn notes_save_note(
    jade: State<'_, Arc<AppJade>>,
    path: String,
    content: String,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.save_note(&path, &content)).await
}

#[tauri::command]
pub async fn notes_create_canvas(
    jade: State<'_, Arc<AppJade>>,
    folder: Option<String>,
    name: String,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.create_canvas(folder, &name)).await
}

#[tauri::command]
pub async fn notes_read_canvas(
    jade: State<'_, Arc<AppJade>>,
    path: String,
) -> Result<CanvasView, ErrorView> {
    blocking(&jade, move |jade| jade.read_canvas(&path)).await
}

#[tauri::command]
pub async fn notes_save_canvas(
    jade: State<'_, Arc<AppJade>>,
    path: String,
    canvas: CanvasView,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.save_canvas(&path, canvas)).await
}

#[tauri::command]
pub async fn notes_create_base(
    jade: State<'_, Arc<AppJade>>,
    folder: Option<String>,
    name: String,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.create_base(folder, &name)).await
}

#[tauri::command]
pub async fn notes_create_note(
    jade: State<'_, Arc<AppJade>>,
    folder: Option<String>,
    title: String,
    from: Option<String>,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.create_note(folder, &title, from)).await
}

#[tauri::command]
pub async fn notes_create_folder(
    jade: State<'_, Arc<AppJade>>,
    path: String,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.create_folder(&path)).await
}

#[tauri::command]
pub async fn notes_rename_entry(
    jade: State<'_, Arc<AppJade>>,
    from: String,
    to: String,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.rename_entry(&from, &to)).await
}

#[tauri::command]
pub async fn notes_merge_note(
    jade: State<'_, Arc<AppJade>>,
    source: String,
    target: String,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.merge_note(&source, &target)).await
}

#[tauri::command]
pub async fn notes_delete_entry(
    jade: State<'_, Arc<AppJade>>,
    path: String,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.delete_entry(&path)).await
}

#[tauri::command]
pub async fn notes_search(
    jade: State<'_, Arc<AppJade>>,
    query: String,
    order: SearchOrderView,
) -> Result<Vec<SearchHitView>, ErrorView> {
    blocking(&jade, move |jade| jade.search(&query, order)).await
}

#[tauri::command]
pub async fn notes_read_properties(
    jade: State<'_, Arc<AppJade>>,
    content: String,
) -> Result<NotePropertiesView, ErrorView> {
    blocking(&jade, move |jade| jade.read_properties(content)).await
}

#[tauri::command]
pub async fn notes_write_properties(
    jade: State<'_, Arc<AppJade>>,
    content: String,
    properties: Vec<PropertyView>,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| {
        jade.write_properties(content, properties)
    })
    .await
}

#[tauri::command]
pub async fn notes_list_tags(jade: State<'_, Arc<AppJade>>) -> Result<Vec<TagView>, ErrorView> {
    blocking(&jade, |jade| jade.list_tags()).await
}

#[tauri::command]
pub async fn notes_list_workspaces(
    jade: State<'_, Arc<AppJade>>,
) -> Result<WorkspaceListView, ErrorView> {
    blocking(&jade, |jade| jade.list_workspaces()).await
}

#[tauri::command]
pub async fn notes_save_workspace(
    jade: State<'_, Arc<AppJade>>,
    name: String,
    layout: WorkspaceLayoutView,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.save_workspace(name, layout)).await
}

#[tauri::command]
pub async fn notes_load_workspace(
    jade: State<'_, Arc<AppJade>>,
    name: String,
) -> Result<WorkspaceLayoutView, ErrorView> {
    blocking(&jade, move |jade| jade.load_workspace(name)).await
}

#[tauri::command]
pub async fn notes_delete_workspace(
    jade: State<'_, Arc<AppJade>>,
    name: String,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.delete_workspace(name)).await
}

#[tauri::command]
pub async fn notes_list_bookmarks(
    jade: State<'_, Arc<AppJade>>,
) -> Result<Vec<BookmarkView>, ErrorView> {
    blocking(&jade, |jade| jade.list_bookmarks()).await
}

#[tauri::command]
pub async fn notes_add_bookmark(
    jade: State<'_, Arc<AppJade>>,
    bookmark: NewBookmarkView,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.add_bookmark(bookmark)).await
}

#[tauri::command]
pub async fn notes_remove_bookmark(
    jade: State<'_, Arc<AppJade>>,
    position: Vec<u32>,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.remove_bookmark(&position)).await
}

#[tauri::command]
pub async fn notes_move_bookmark(
    jade: State<'_, Arc<AppJade>>,
    from: Vec<u32>,
    to: Vec<u32>,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.move_bookmark(&from, &to)).await
}

#[tauri::command]
pub async fn notes_list_properties(
    jade: State<'_, Arc<AppJade>>,
) -> Result<Vec<PropertySummaryView>, ErrorView> {
    blocking(&jade, |jade| jade.list_properties()).await
}

#[tauri::command]
pub async fn notes_set_note_property(
    jade: State<'_, Arc<AppJade>>,
    path: String,
    key: String,
    value: PropertyValueView,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| {
        jade.set_note_property(&path, &key, value)
    })
    .await
}

#[tauri::command]
pub async fn notes_rename_property(
    jade: State<'_, Arc<AppJade>>,
    from: String,
    to: String,
) -> Result<u32, ErrorView> {
    blocking(&jade, move |jade| jade.rename_property(&from, &to)).await
}

#[tauri::command]
pub async fn notes_get_properties_display(
    jade: State<'_, Arc<AppJade>>,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.properties_display()).await
}

#[tauri::command]
pub async fn notes_set_properties_display(
    jade: State<'_, Arc<AppJade>>,
    mode: String,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.set_properties_display(&mode)).await
}

#[tauri::command]
pub async fn notes_get_editor_settings(
    jade: State<'_, Arc<AppJade>>,
) -> Result<EditorSettingsView, ErrorView> {
    blocking(&jade, move |jade| jade.editor_settings()).await
}

#[tauri::command]
pub async fn notes_set_editor_setting(
    jade: State<'_, Arc<AppJade>>,
    key: String,
    enabled: bool,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.set_editor_setting(&key, enabled)).await
}

#[tauri::command]
pub async fn notes_get_appearance(
    jade: State<'_, Arc<AppJade>>,
) -> Result<AppearanceView, ErrorView> {
    blocking(&jade, move |jade| jade.appearance()).await
}

#[tauri::command]
pub async fn notes_set_appearance(
    jade: State<'_, Arc<AppJade>>,
    appearance: AppearanceView,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.set_appearance(appearance)).await
}

#[tauri::command]
pub async fn notes_read_snippet(
    jade: State<'_, Arc<AppJade>>,
    name: String,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.read_snippet(&name)).await
}

#[tauri::command]
pub async fn notes_get_files_and_links(
    jade: State<'_, Arc<AppJade>>,
) -> Result<FilesAndLinksView, ErrorView> {
    blocking(&jade, move |jade| jade.files_and_links()).await
}

#[tauri::command]
pub async fn notes_set_files_and_links(
    jade: State<'_, Arc<AppJade>>,
    settings: FilesAndLinksView,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.set_files_and_links(settings)).await
}

#[tauri::command]
pub async fn notes_get_hotkeys(
    jade: State<'_, Arc<AppJade>>,
) -> Result<Vec<CommandHotkeysView>, ErrorView> {
    blocking(&jade, move |jade| jade.hotkeys()).await
}

#[tauri::command]
pub async fn notes_set_hotkeys(
    jade: State<'_, Arc<AppJade>>,
    command: String,
    hotkeys: Option<Vec<HotkeyView>>,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.set_hotkeys(&command, hotkeys)).await
}

#[tauri::command]
pub async fn notes_get_pinned_commands(
    jade: State<'_, Arc<AppJade>>,
) -> Result<Vec<String>, ErrorView> {
    blocking(&jade, move |jade| jade.pinned_commands()).await
}

#[tauri::command]
pub async fn notes_set_pinned_commands(
    jade: State<'_, Arc<AppJade>>,
    ids: Vec<String>,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.set_pinned_commands(ids)).await
}

#[tauri::command]
pub async fn notes_set_property_type(
    jade: State<'_, Arc<AppJade>>,
    name: String,
    kind: String,
) -> Result<(), ErrorView> {
    blocking(&jade, move |jade| jade.set_property_type(&name, &kind)).await
}

#[tauri::command]
pub async fn notes_query_base(
    jade: State<'_, Arc<AppJade>>,
    path: String,
    view: Option<String>,
) -> Result<BaseTableView, ErrorView> {
    blocking(&jade, move |jade| jade.query_base(&path, view)).await
}

#[tauri::command]
pub async fn notes_add_note_to_base(
    jade: State<'_, Arc<AppJade>>,
    base: String,
    view: Option<String>,
    title: String,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| {
        jade.add_note_to_base(&base, view, &title)
    })
    .await
}

#[tauri::command]
pub async fn notes_edit_base_view(
    jade: State<'_, Arc<AppJade>>,
    path: String,
    view: u32,
    edit: ViewEditView,
) -> Result<u32, ErrorView> {
    blocking(&jade, move |jade| jade.edit_base_view(&path, view, edit)).await
}

#[tauri::command]
pub async fn notes_query_embedded_base(
    jade: State<'_, Arc<AppJade>>,
    note: String,
    base: EmbeddedBaseView,
    view: Option<String>,
) -> Result<BaseTableView, ErrorView> {
    blocking(&jade, move |jade| {
        jade.query_embedded_base(&note, base, view)
    })
    .await
}

#[tauri::command]
pub async fn notes_list_snapshots(
    jade: State<'_, Arc<AppJade>>,
) -> Result<Vec<SnapshotView>, ErrorView> {
    blocking(&jade, |jade| jade.list_snapshots()).await
}

#[tauri::command]
pub async fn notes_read_snapshot(
    jade: State<'_, Arc<AppJade>>,
    path: String,
    taken_at: i64,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.read_snapshot(&path, taken_at)).await
}

#[tauri::command]
pub async fn notes_graph(jade: State<'_, Arc<AppJade>>) -> Result<GraphView, ErrorView> {
    blocking(&jade, |jade| jade.graph()).await
}

#[tauri::command]
pub async fn notes_find_backlinks(
    jade: State<'_, Arc<AppJade>>,
    path: String,
) -> Result<Vec<BacklinkView>, ErrorView> {
    blocking(&jade, move |jade| jade.backlinks(&path)).await
}

#[tauri::command]
pub async fn notes_find_unlinked_mentions(
    jade: State<'_, Arc<AppJade>>,
    path: String,
) -> Result<Vec<MentionView>, ErrorView> {
    blocking(&jade, move |jade| jade.unlinked_mentions(&path)).await
}

#[tauri::command]
pub async fn notes_find_outgoing_mentions(
    jade: State<'_, Arc<AppJade>>,
    path: String,
    content: String,
) -> Result<Vec<OutgoingMentionView>, ErrorView> {
    blocking(&jade, move |jade| jade.outgoing_mentions(&path, &content)).await
}

#[tauri::command]
pub async fn notes_link_mention(
    jade: State<'_, Arc<AppJade>>,
    source: String,
    target: String,
    start: usize,
) -> Result<bool, ErrorView> {
    blocking(&jade, move |jade| {
        jade.link_mention(&source, &target, start)
    })
    .await
}

#[tauri::command]
pub async fn notes_resolve_links(
    jade: State<'_, Arc<AppJade>>,
    targets: Vec<String>,
    from: Option<String>,
) -> Result<Vec<ResolvedLinkView>, ErrorView> {
    blocking(&jade, move |jade| jade.resolve_links(targets, from)).await
}

#[tauri::command]
pub async fn notes_list_outgoing_links(
    jade: State<'_, Arc<AppJade>>,
    from: String,
    text: String,
) -> Result<Vec<ResolvedLinkView>, ErrorView> {
    blocking(&jade, move |jade| jade.list_outgoing_links(from, text)).await
}

#[tauri::command]
pub async fn notes_write_link(
    jade: State<'_, Arc<AppJade>>,
    from: String,
    target: String,
    embed: bool,
) -> Result<String, ErrorView> {
    blocking(&jade, move |jade| jade.write_link(&from, &target, embed)).await
}

#[tauri::command]
pub async fn notes_open_daily_note(
    jade: State<'_, Arc<AppJade>>,
    date: String,
    hour: u32,
    minute: u32,
) -> Result<FollowedLinkView, ErrorView> {
    blocking(&jade, move |jade| jade.open_daily_note(&date, hour, minute)).await
}

#[tauri::command]
pub async fn notes_create_unique_note(
    jade: State<'_, Arc<AppJade>>,
    date: String,
    hour: u32,
    minute: u32,
) -> Result<FollowedLinkView, ErrorView> {
    blocking(&jade, move |jade| {
        jade.create_unique_note(&date, hour, minute)
    })
    .await
}

#[tauri::command]
pub async fn notes_list_templates(jade: State<'_, Arc<AppJade>>) -> Result<Vec<String>, ErrorView> {
    blocking(&jade, |jade| jade.list_templates()).await
}

#[tauri::command]
pub async fn notes_insert_template(
    jade: State<'_, Arc<AppJade>>,
    insertion: TemplateInsertionView,
) -> Result<InsertedTemplateView, ErrorView> {
    blocking(&jade, move |jade| jade.insert_template(insertion)).await
}

#[tauri::command]
pub async fn notes_follow_link(
    jade: State<'_, Arc<AppJade>>,
    target: String,
    from: Option<String>,
) -> Result<FollowedLinkView, ErrorView> {
    blocking(&jade, move |jade| jade.follow_link(&target, from)).await
}

#[tauri::command]
pub async fn notes_delete_vault(
    app: AppHandle,
    jade: State<'_, Arc<AppJade>>,
    path: String,
) -> Result<PreferencesView, ErrorView> {
    let container = super::app::app_capabilities(app)?.managed_vaults_folder;
    blocking(&jade, move |jade| {
        jade.delete_vault(&path, container.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn notes_resolve_files(
    jade: State<'_, Arc<AppJade>>,
    targets: Vec<String>,
    from: Option<String>,
) -> Result<Vec<ResolvedLinkView>, ErrorView> {
    blocking(&jade, move |jade| jade.resolve_files(targets, from)).await
}

#[tauri::command]
pub async fn notes_save_attachment(
    jade: State<'_, Arc<AppJade>>,
    request: Request<'_>,
) -> Result<AttachmentView, ErrorView> {
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .and_then(percent_decode)
            .unwrap_or_default()
    };
    let note = header("x-note");
    let file_name = header("x-file-name");
    let InvokeBody::Raw(content) = request.body() else {
        return Err(ErrorView::unexpected("expected the file bytes".to_string()));
    };
    let content = content.clone();
    blocking(&jade, move |jade| {
        jade.save_attachment(&note, &file_name, content)
    })
    .await
}
