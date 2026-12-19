import type { AppearanceView } from "../../shared/bindings/AppearanceView";
import type { CanvasView } from "../../shared/bindings/CanvasView";
import type { CommandHotkeysView } from "../../shared/bindings/CommandHotkeysView";
import type { HotkeyView } from "../../shared/bindings/HotkeyView";
import type { EditorSettingsView } from "../../shared/bindings/EditorSettingsView";
import type { FilesAndLinksView } from "../../shared/bindings/FilesAndLinksView";
import type { GraphView } from "../../shared/bindings/GraphView";
import type { SnapshotView } from "../../shared/bindings/SnapshotView";
import { convertFileSrc } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { BookmarkView } from "../../shared/bindings/BookmarkView";
import type { NewBookmarkView } from "../../shared/bindings/NewBookmarkView";
import type { InsertedTemplateView } from "../../shared/bindings/InsertedTemplateView";
import type { TemplateInsertionView } from "../../shared/bindings/TemplateInsertionView";
import type { AttachmentView } from "../../shared/bindings/AttachmentView";
import type { ChangedPathsView } from "../../shared/bindings/ChangedPathsView";
import type { EntryView } from "../../shared/bindings/EntryView";
import type { FlushRequestView } from "../../shared/bindings/FlushRequestView";
import type { BacklinkView } from "../../shared/bindings/BacklinkView";
import type { MentionView } from "../../shared/bindings/MentionView";
import type { OutgoingMentionView } from "../../shared/bindings/OutgoingMentionView";
import type { ViewEditView } from "../../shared/bindings/ViewEditView";
import type { EmbeddedBaseView } from "../../shared/bindings/EmbeddedBaseView";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import type { FollowedLinkView } from "../../shared/bindings/FollowedLinkView";
import type { NotePropertiesView } from "../../shared/bindings/NotePropertiesView";
import type { ResolvedLinkView } from "../../shared/bindings/ResolvedLinkView";
import type { PreferencesView } from "../../shared/bindings/PreferencesView";
import type { PropertySummaryView } from "../../shared/bindings/PropertySummaryView";
import type { PropertyTypeView } from "../../shared/bindings/PropertyTypeView";
import type { PropertyValueView } from "../../shared/bindings/PropertyValueView";
import type { PropertyView } from "../../shared/bindings/PropertyView";
import type { SearchOrderView } from "../../shared/bindings/SearchOrderView";
import type { SearchHitView } from "../../shared/bindings/SearchHitView";
import type { SyncReportView } from "../../shared/bindings/SyncReportView";
import type { TagView } from "../../shared/bindings/TagView";
import type { VaultView } from "../../shared/bindings/VaultView";
import { call } from "../../shared/gateway/call";
import type { WorkspaceLayoutView } from "../../shared/bindings/WorkspaceLayoutView";
import type { WorkspaceListView } from "../../shared/bindings/WorkspaceListView";

export const notesGateway = {
  openVault: (path: string) => call<VaultView>("notes_open_vault", { path }),
  createVault: (parent: string, name: string) =>
    call<VaultView>("notes_create_vault", { parent, name }),
  deleteVault: (path: string) =>
    call<PreferencesView>("notes_delete_vault", { path }),
  listEntries: () => call<EntryView[]>("notes_list_entries"),
  createCanvas: (folder: string | null, name: string) =>
    call<string>("notes_create_canvas", { folder, name }),
  readCanvas: (path: string) => call<CanvasView>("notes_read_canvas", { path }),
  saveCanvas: (path: string, canvas: CanvasView) =>
    call<null>("notes_save_canvas", { path, canvas }),
  createBase: (folder: string | null, name: string) =>
    call<string>("notes_create_base", { folder, name }),
  createNote: (folder: string | null, title: string, from: string | null) =>
    call<string>("notes_create_note", { folder, title, from }),
  createFolder: (path: string) => call<string>("notes_create_folder", { path }),
  renameEntry: (from: string, to: string) =>
    call<string>("notes_rename_entry", { from, to }),
  deleteEntry: (path: string) => call<null>("notes_delete_entry", { path }),
  mergeNote: (source: string, target: string) =>
    call<string>("notes_merge_note", { source, target }),
  readNote: (path: string) => call<string>("notes_read_note", { path }),
  graph: () => call<GraphView>("notes_graph"),
  listSnapshots: () => call<SnapshotView[]>("notes_list_snapshots"),
  readSnapshot: (path: string, takenAt: number) =>
    call<string>("notes_read_snapshot", { path, takenAt }),
  search: (query: string, order: SearchOrderView) =>
    call<SearchHitView[]>("notes_search", { query, order }),
  listTemplates: () => call<string[]>("notes_list_templates"),
  insertTemplate: (insertion: TemplateInsertionView) =>
    call<InsertedTemplateView>("notes_insert_template", { insertion }),
  readProperties: (content: string) =>
    call<NotePropertiesView>("notes_read_properties", { content }),
  writeProperties: (content: string, properties: PropertyView[]) =>
    call<string>("notes_write_properties", { content, properties }),
  listTags: () => call<TagView[]>("notes_list_tags"),
  listBookmarks: () => call<BookmarkView[]>("notes_list_bookmarks"),
  addBookmark: (bookmark: NewBookmarkView) =>
    call<null>("notes_add_bookmark", { bookmark }),
  removeBookmark: (position: number[]) =>
    call<null>("notes_remove_bookmark", { position }),
  moveBookmark: (from: number[], to: number[]) =>
    call<null>("notes_move_bookmark", { from, to }),
  listProperties: () => call<PropertySummaryView[]>("notes_list_properties"),
  setNoteProperty: (path: string, key: string, value: PropertyValueView) =>
    call<null>("notes_set_note_property", { path, key, value }),
  renameProperty: (from: string, to: string) =>
    call<number>("notes_rename_property", { from, to }),
  setPropertyType: (name: string, kind: PropertyTypeView) =>
    call<null>("notes_set_property_type", {
      name,
      kind: OBSIDIAN_TYPE_NAMES[kind],
    }),
  resolveLinks: (targets: string[], from: string | null = null) =>
    call<ResolvedLinkView[]>("notes_resolve_links", { targets, from }),
  resolveFiles: (targets: string[], from: string | null = null) =>
    call<ResolvedLinkView[]>("notes_resolve_files", { targets, from }),
  listWorkspaces: () => call<WorkspaceListView>("notes_list_workspaces"),
  saveWorkspace: (name: string, layout: WorkspaceLayoutView) =>
    call<null>("notes_save_workspace", { name, layout }),
  loadWorkspace: (name: string) =>
    call<WorkspaceLayoutView>("notes_load_workspace", { name }),
  deleteWorkspace: (name: string) =>
    call<null>("notes_delete_workspace", { name }),
  listOutgoingLinks: (from: string, text: string) =>
    call<ResolvedLinkView[]>("notes_list_outgoing_links", { from, text }),
  writeLink: (from: string, target: string, embed = false) =>
    call<string>("notes_write_link", { from, target, embed }),
  saveAttachment: (note: string, fileName: string, content: Uint8Array) =>
    call<AttachmentView>("notes_save_attachment", content, {
      headers: {
        "x-note": encodeURIComponent(note),
        "x-file-name": encodeURIComponent(fileName),
      },
    }),
  fileUrl: (vault: string, path: string) => convertFileSrc(`${vault}/${path}`),
  queryBase: (path: string, view: string | null) =>
    call<BaseTableView>("notes_query_base", { path, view }),
  queryEmbeddedBase: (
    note: string,
    base: EmbeddedBaseView,
    view: string | null,
  ) => call<BaseTableView>("notes_query_embedded_base", { note, base, view }),
  getPropertiesDisplay: () => call<string>("notes_get_properties_display"),
  setPropertiesDisplay: (mode: string) =>
    call<null>("notes_set_properties_display", { mode }),
  getEditorSettings: () =>
    call<EditorSettingsView>("notes_get_editor_settings"),
  setEditorSetting: (key: string, enabled: boolean) =>
    call<null>("notes_set_editor_setting", { key, enabled }),
  getAppearance: () => call<AppearanceView>("notes_get_appearance"),
  setAppearance: (appearance: AppearanceView) =>
    call<null>("notes_set_appearance", { appearance }),
  readSnippet: (name: string) => call<string>("notes_read_snippet", { name }),
  getFilesAndLinks: () => call<FilesAndLinksView>("notes_get_files_and_links"),
  setFilesAndLinks: (settings: FilesAndLinksView) =>
    call<null>("notes_set_files_and_links", { settings }),
  getHotkeys: () => call<CommandHotkeysView[]>("notes_get_hotkeys"),
  setHotkeys: (command: string, hotkeys: HotkeyView[] | null) =>
    call<null>("notes_set_hotkeys", { command, hotkeys }),
  getPinnedCommands: () => call<string[]>("notes_get_pinned_commands"),
  setPinnedCommands: (ids: string[]) =>
    call<null>("notes_set_pinned_commands", { ids }),
  addNoteToBase: (base: string, view: string | null, title: string) =>
    call<string>("notes_add_note_to_base", { base, view, title }),
  editBaseView: (path: string, view: number, edit: ViewEditView) =>
    call<number>("notes_edit_base_view", { path, view, edit }),
  findBacklinks: (path: string) =>
    call<BacklinkView[]>("notes_find_backlinks", { path }),
  findUnlinkedMentions: (path: string) =>
    call<MentionView[]>("notes_find_unlinked_mentions", { path }),
  findOutgoingMentions: (path: string, content: string) =>
    call<OutgoingMentionView[]>("notes_find_outgoing_mentions", {
      path,
      content,
    }),
  linkMention: (source: string, target: string, start: number) =>
    call<boolean>("notes_link_mention", { source, target, start }),
  saveNote: (path: string, content: string) =>
    call<null>("notes_save_note", { path, content }),
  openDailyNote: (date: string, hour: number, minute: number) =>
    call<FollowedLinkView>("notes_open_daily_note", { date, hour, minute }),
  createUniqueNote: (date: string, hour: number, minute: number) =>
    call<FollowedLinkView>("notes_create_unique_note", { date, hour, minute }),
  followLink: (target: string, from: string | null) =>
    call<FollowedLinkView>("notes_follow_link", { target, from }),
  acknowledgeFlush: (id: number) =>
    call<null>("editor_flush_completed", { id }),
  onFlushRequested: (handler: (id: number) => void): Promise<UnlistenFn> =>
    listen<FlushRequestView>("editor://flush-requested", (event) =>
      handler(event.payload.id),
    ),
  onSynchronized: (
    handler: (changedPaths: string[]) => void,
  ): Promise<UnlistenFn> =>
    listen<SyncReportView>("sync://finished", (event) =>
      handler(event.payload.changedPaths),
    ),
  onChanged: (handler: (paths: string[]) => void): Promise<UnlistenFn> =>
    listen<ChangedPathsView>("notes://changed", (event) =>
      handler(event.payload.paths),
    ),
};

const OBSIDIAN_TYPE_NAMES: Record<PropertyTypeView, string> = {
  text: "text",
  list: "multitext",
  number: "number",
  checkbox: "checkbox",
  date: "date",
  dateTime: "datetime",
  tags: "tags",
  aliases: "aliases",
};
