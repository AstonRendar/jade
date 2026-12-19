use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use jade_notes::application::add_bookmark::{AddBookmark, AddBookmarkRequest};
use jade_notes::application::add_note_to_base::{AddNoteToBase, AddNoteToBaseRequest};
use jade_notes::application::build_graph::{BuildGraph, BuildGraphRequest};
use jade_notes::application::create_base::{CreateBase, CreateBaseRequest};
use jade_notes::application::create_canvas::{CreateCanvas, CreateCanvasRequest};
use jade_notes::application::create_folder::{CreateFolder, CreateFolderRequest};
use jade_notes::application::create_note::{CreateNote, CreateNoteRequest};
use jade_notes::application::create_vault::{CreateVault, CreateVaultRequest};
use jade_notes::application::delete_entry::{DeleteEntry, DeleteEntryRequest};
use jade_notes::application::delete_vault::{DeleteVault, DeleteVaultRequest};
use jade_notes::application::delete_workspace::{DeleteWorkspace, DeleteWorkspaceRequest};
use jade_notes::application::edit_base_view::{EditBaseView, EditBaseViewRequest};
use jade_notes::application::error::NotesError;
use jade_notes::application::find_backlinks::{FindBacklinks, FindBacklinksRequest};
use jade_notes::application::find_outgoing_mentions::{
    FindOutgoingMentions, FindOutgoingMentionsRequest,
};
use jade_notes::application::find_unlinked_mentions::{
    FindUnlinkedMentions, FindUnlinkedMentionsRequest,
};
use jade_notes::application::follow_link::{FollowLink, FollowLinkRequest};
use jade_notes::application::insert_template::{InsertTemplate, InsertTemplateRequest};
use jade_notes::application::link_mention::{LinkMention, LinkMentionRequest};
use jade_notes::application::list_bookmarks::{ListBookmarks, ListBookmarksRequest};
use jade_notes::application::list_outgoing_links::{ListOutgoingLinks, ListOutgoingLinksRequest};
use jade_notes::application::list_properties::{ListProperties, ListPropertiesRequest};
use jade_notes::application::list_snapshots::{ListSnapshots, ListSnapshotsRequest};
use jade_notes::application::list_tags::{ListTags, ListTagsRequest};
use jade_notes::application::list_templates::{ListTemplates, ListTemplatesRequest};
use jade_notes::application::list_vault_entries::{ListVaultEntries, ListVaultEntriesRequest};
use jade_notes::application::list_workspaces::{ListWorkspaces, ListWorkspacesRequest};
use jade_notes::application::load_workspace::{LoadWorkspace, LoadWorkspaceRequest};
use jade_notes::application::merge_note::{MergeNote, MergeNoteRequest};
use jade_notes::application::move_bookmark::{MoveBookmark, MoveBookmarkRequest};
use jade_notes::application::open_dated_note::{
    DatedNoteKind, OpenDatedNote, OpenDatedNoteRequest, DAILY_NOTE, UNIQUE_NOTE,
};
use jade_notes::application::open_vault::{OpenVault, OpenVaultRequest};
use jade_notes::application::query_base::{BaseSource, QueryBase, QueryBaseRequest};
use jade_notes::application::read_appearance::{ReadAppearance, ReadAppearanceRequest};
use jade_notes::application::read_canvas::{ReadCanvas, ReadCanvasRequest};
use jade_notes::application::read_editor_settings::{
    ReadEditorSettings, ReadEditorSettingsRequest,
};
use jade_notes::application::read_files_and_links::{ReadFilesAndLinks, ReadFilesAndLinksRequest};
use jade_notes::application::read_hotkeys::{ReadHotkeys, ReadHotkeysRequest};
use jade_notes::application::read_note::{ReadNote, ReadNoteRequest};
use jade_notes::application::read_pinned_commands::{
    ReadPinnedCommands, ReadPinnedCommandsRequest,
};
use jade_notes::application::read_properties::{ReadProperties, ReadPropertiesRequest};
use jade_notes::application::read_properties_display::{
    ReadPropertiesDisplay, ReadPropertiesDisplayRequest,
};
use jade_notes::application::read_snapshot::{ReadSnapshot, ReadSnapshotRequest};
use jade_notes::application::read_snippet::{ReadSnippet, ReadSnippetRequest};
use jade_notes::application::remove_bookmark::{RemoveBookmark, RemoveBookmarkRequest};
use jade_notes::application::rename_entry::{RenameEntry, RenameEntryRequest};
use jade_notes::application::rename_property::{RenameProperty, RenamePropertyRequest};
use jade_notes::application::resolve_files::{ResolveFiles, ResolveFilesRequest};
use jade_notes::application::resolve_links::{ResolveLinks, ResolveLinksRequest};
use jade_notes::application::save_attachment::{SaveAttachment, SaveAttachmentRequest};
use jade_notes::application::save_canvas::{SaveCanvas, SaveCanvasRequest};
use jade_notes::application::save_note::{SaveNote, SaveNoteRequest};
use jade_notes::application::save_workspace::{SaveWorkspace, SaveWorkspaceRequest};
use jade_notes::application::search_notes::{SearchNotes, SearchNotesRequest};
use jade_notes::application::set_appearance::{SetAppearance, SetAppearanceRequest};
use jade_notes::application::set_editor_setting::{SetEditorSetting, SetEditorSettingRequest};
use jade_notes::application::set_files_and_links::{SetFilesAndLinks, SetFilesAndLinksRequest};
use jade_notes::application::set_hotkeys::{SetHotkeys, SetHotkeysRequest};
use jade_notes::application::set_note_property::{SetNoteProperty, SetNotePropertyRequest};
use jade_notes::application::set_pinned_commands::{SetPinnedCommands, SetPinnedCommandsRequest};
use jade_notes::application::set_properties_display::{
    SetPropertiesDisplay, SetPropertiesDisplayRequest,
};
use jade_notes::application::set_property_type::{SetPropertyType, SetPropertyTypeRequest};
use jade_notes::application::take_snapshot::{TakeSnapshot, TakeSnapshotRequest};
use jade_notes::application::write_link::{WriteLink, WriteLinkRequest};
use jade_notes::application::write_properties::{WriteProperties, WritePropertiesRequest};
use jade_notes::domain::port::SystemTrash;
use jade_notes::infrastructure::{
    FsNoteRepository, FsSnapshotStore, SystemClock as NotesClock, YamlDataFormat,
};
use jade_preferences::application::forget_vault::{ForgetVault, ForgetVaultRequest};
use jade_preferences::application::get_preferences::GetPreferences;
use jade_preferences::application::remember_command::{RememberCommand, RememberCommandRequest};
use jade_preferences::application::remember_vault::{RememberVault, RememberVaultRequest};
use jade_preferences::application::update_preferences::{
    UpdatePreferences, UpdatePreferencesRequest,
};
use jade_preferences::infrastructure::JsonFilePreferencesRepository;
use jade_shared::application::use_case::UseCase;
use jade_sync::application::check_access_token::CheckAccessToken;
use jade_sync::application::clone_repository::{CloneRepository, CloneRepositoryRequest};
use jade_sync::application::connect_remote::{ConnectRemote, ConnectRemoteRequest};
use jade_sync::application::get_repository_status::{
    GetRepositoryStatus, GetRepositoryStatusRequest,
};
use jade_sync::application::init_repository::{InitRepository, InitRepositoryRequest};
use jade_sync::application::list_branches::{ListBranches, ListBranchesRequest};
use jade_sync::application::list_note_history::{ListNoteHistory, ListNoteHistoryRequest};
use jade_sync::application::read_note_revision::{ReadNoteRevision, ReadNoteRevisionRequest};
use jade_sync::application::store_access_token::{StoreAccessToken, StoreAccessTokenRequest};
use jade_sync::application::switch_branch::{SwitchBranch, SwitchBranchRequest};
use jade_sync::application::synchronize_vault::{SynchronizeVault, SynchronizeVaultRequest};
use jade_sync::domain::port::{Clock, CredentialStore, DeviceInfo};
use jade_sync::domain::value_object::RemoteUrl;
use jade_sync::infrastructure::Git2VersionControl;

use crate::errors::{ErrorCode, ErrorView};
use crate::view_models::{
    AppearanceView, AttachmentView, BacklinkView, BaseTableView, BookmarkView, BranchListView,
    CanvasView, CommandHotkeysView, EditorSettingsView, EmbeddedBaseView, EntryView,
    FilesAndLinksView, FollowedLinkView, GraphView, HotkeyView, InsertedTemplateView, MentionView,
    NewBookmarkView, NotePropertiesView, OutgoingMentionView, PreferencesView, PropertySummaryView,
    PropertyValueView, PropertyView, RepositoryStatusView, ResolvedLinkView, RevisionView,
    SearchHitView, SearchOrderView, SnapshotView, SyncReportView, TagView, TemplateInsertionView,
    VaultView, ViewEditView, WorkspaceLayoutView, WorkspaceListView,
};

const HISTORY_LIMIT: usize = 100;

pub struct Jade<C, K, D, T> {
    preferences: JsonFilePreferencesRepository,
    snapshots: FsSnapshotStore,
    credentials: C,
    clock: K,
    device: D,
    trash: T,
    vault: Mutex<Option<String>>,
    exclusive: Mutex<()>,
}

impl<C, K, D, T> Jade<C, K, D, T>
where
    C: CredentialStore,
    K: Clock,
    D: DeviceInfo,
    T: SystemTrash,
{
    pub fn new(
        preferences_file: PathBuf,
        snapshots_folder: PathBuf,
        credentials: C,
        clock: K,
        device: D,
        trash: T,
    ) -> Self {
        Self {
            preferences: JsonFilePreferencesRepository::new(preferences_file),
            snapshots: FsSnapshotStore::new(snapshots_folder),
            credentials,
            clock,
            device,
            trash,
            vault: Mutex::new(None),
            exclusive: Mutex::new(()),
        }
    }

    pub fn current_vault(&self) -> Option<String> {
        self.vault.lock().ok().and_then(|vault| vault.clone())
    }

    pub fn open_vault(&self, path: &str) -> Result<VaultView, ErrorView> {
        let info = OpenVault::new(FsNoteRepository).execute(OpenVaultRequest {
            vault_root: path.to_string(),
        })?;
        RememberVault::new(&self.preferences).execute(RememberVaultRequest {
            path: path.to_string(),
        })?;
        *self.vault.lock().map_err(poisoned)? = Some(path.to_string());
        Ok(info.into())
    }

    pub fn create_vault(&self, parent: &str, name: &str) -> Result<VaultView, ErrorView> {
        let info = CreateVault::new(FsNoteRepository).execute(CreateVaultRequest {
            parent: parent.to_string(),
            name: name.to_string(),
        })?;
        self.open_vault(&info.root.as_path().display().to_string())
    }

    pub fn list_entries(&self) -> Result<Vec<EntryView>, ErrorView> {
        let entries = ListVaultEntries::new(FsNoteRepository).execute(ListVaultEntriesRequest {
            vault_root: self.vault()?,
        })?;
        Ok(entries.into_iter().map(EntryView::from).collect())
    }

    pub fn read_note(&self, path: &str) -> Result<String, ErrorView> {
        Ok(ReadNote::new(FsNoteRepository).execute(ReadNoteRequest {
            vault_root: self.vault()?,
            path: path.to_string(),
        })?)
    }

    pub fn save_note(&self, path: &str, content: &str) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        let vault_root = self.vault()?;
        SaveNote::new(FsNoteRepository).execute(SaveNoteRequest {
            vault_root: vault_root.clone(),
            path: path.to_string(),
            content: content.to_string(),
        })?;
        self.keep_snapshot(vault_root, path, content);
        Ok(())
    }

    fn keep_snapshot(&self, vault_root: String, path: &str, content: &str) {
        let _ =
            TakeSnapshot::new(self.snapshots.clone(), NotesClock).execute(TakeSnapshotRequest {
                vault_root,
                path: path.to_string(),
                content: content.to_string(),
            });
    }

    pub fn list_snapshots(&self) -> Result<Vec<SnapshotView>, ErrorView> {
        let snapshots =
            ListSnapshots::new(self.snapshots.clone()).execute(ListSnapshotsRequest {
                vault_root: self.vault()?,
            })?;
        Ok(snapshots.into_iter().map(SnapshotView::from).collect())
    }

    pub fn read_snapshot(&self, path: &str, taken_at: i64) -> Result<String, ErrorView> {
        Ok(
            ReadSnapshot::new(self.snapshots.clone()).execute(ReadSnapshotRequest {
                vault_root: self.vault()?,
                path: path.to_string(),
                taken_at,
            })?,
        )
    }

    pub fn create_note(
        &self,
        folder: Option<String>,
        title: &str,
        from: Option<String>,
    ) -> Result<String, ErrorView> {
        let _exclusive = self.exclusive()?;
        let path =
            CreateNote::new(FsNoteRepository, YamlDataFormat).execute(CreateNoteRequest {
                vault_root: self.vault()?,
                folder,
                title: title.to_string(),
                from,
            })?;
        Ok(path.as_str().to_string())
    }

    pub fn create_base(&self, folder: Option<String>, name: &str) -> Result<String, ErrorView> {
        let _exclusive = self.exclusive()?;
        let path = CreateBase::new(FsNoteRepository).execute(CreateBaseRequest {
            vault_root: self.vault()?,
            folder,
            name: name.to_string(),
        })?;
        Ok(path.as_str().to_string())
    }

    pub fn create_canvas(&self, folder: Option<String>, name: &str) -> Result<String, ErrorView> {
        let _exclusive = self.exclusive()?;
        let path = CreateCanvas::new(FsNoteRepository).execute(CreateCanvasRequest {
            vault_root: self.vault()?,
            folder,
            name: name.to_string(),
        })?;
        Ok(path.as_str().to_string())
    }

    pub fn read_canvas(&self, path: &str) -> Result<CanvasView, ErrorView> {
        let canvas =
            ReadCanvas::new(FsNoteRepository, YamlDataFormat).execute(ReadCanvasRequest {
                vault_root: self.vault()?,
                path: path.to_string(),
            })?;
        Ok(CanvasView::from(canvas))
    }

    pub fn save_canvas(&self, path: &str, canvas: CanvasView) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SaveCanvas::new(FsNoteRepository, YamlDataFormat).execute(SaveCanvasRequest {
                vault_root: self.vault()?,
                path: path.to_string(),
                nodes: canvas.nodes.into_iter().map(Into::into).collect(),
                edges: canvas.edges.into_iter().map(Into::into).collect(),
            })?,
        )
    }

    pub fn create_folder(&self, path: &str) -> Result<String, ErrorView> {
        let _exclusive = self.exclusive()?;
        let path = CreateFolder::new(FsNoteRepository).execute(CreateFolderRequest {
            vault_root: self.vault()?,
            path: path.to_string(),
        })?;
        Ok(path.as_str().to_string())
    }

    pub fn rename_entry(&self, from: &str, to: &str) -> Result<String, ErrorView> {
        let _exclusive = self.exclusive()?;
        let path = RenameEntry::new(FsNoteRepository).execute(RenameEntryRequest {
            vault_root: self.vault()?,
            from: from.to_string(),
            to: to.to_string(),
        })?;
        Ok(path.as_str().to_string())
    }

    pub fn merge_note(&self, source: &str, target: &str) -> Result<String, ErrorView> {
        let _exclusive = self.exclusive()?;
        let path = MergeNote::new(FsNoteRepository, YamlDataFormat).execute(MergeNoteRequest {
            vault_root: self.vault()?,
            source: source.to_string(),
            target: target.to_string(),
        })?;
        Ok(path.as_str().to_string())
    }

    pub fn delete_entry(&self, path: &str) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            DeleteEntry::new(FsNoteRepository, YamlDataFormat, &self.trash).execute(
                DeleteEntryRequest {
                    vault_root: self.vault()?,
                    path: path.to_string(),
                },
            )?,
        )
    }

    pub fn search(
        &self,
        query: &str,
        order: SearchOrderView,
    ) -> Result<Vec<SearchHitView>, ErrorView> {
        let hits =
            SearchNotes::new(FsNoteRepository, YamlDataFormat).execute(SearchNotesRequest {
                vault_root: self.vault()?,
                query: query.to_string(),
                order: order.into(),
            })?;
        Ok(hits.into_iter().map(SearchHitView::from).collect())
    }

    pub fn graph(&self) -> Result<GraphView, ErrorView> {
        let graph =
            BuildGraph::new(FsNoteRepository, YamlDataFormat).execute(BuildGraphRequest {
                vault_root: self.vault()?,
            })?;
        Ok(GraphView::from(graph))
    }

    pub fn backlinks(&self, path: &str) -> Result<Vec<BacklinkView>, ErrorView> {
        let backlinks = FindBacklinks::new(FsNoteRepository).execute(FindBacklinksRequest {
            vault_root: self.vault()?,
            path: path.to_string(),
        })?;
        Ok(backlinks.into_iter().map(BacklinkView::from).collect())
    }

    pub fn unlinked_mentions(&self, path: &str) -> Result<Vec<MentionView>, ErrorView> {
        let mentions = FindUnlinkedMentions::new(FsNoteRepository, YamlDataFormat).execute(
            FindUnlinkedMentionsRequest {
                vault_root: self.vault()?,
                path: path.to_string(),
            },
        )?;
        Ok(mentions.into_iter().map(MentionView::from).collect())
    }

    pub fn outgoing_mentions(
        &self,
        path: &str,
        content: &str,
    ) -> Result<Vec<OutgoingMentionView>, ErrorView> {
        let mentions = FindOutgoingMentions::new(FsNoteRepository, YamlDataFormat).execute(
            FindOutgoingMentionsRequest {
                vault_root: self.vault()?,
                path: path.to_string(),
                content: content.to_string(),
            },
        )?;
        Ok(mentions
            .into_iter()
            .map(|mention| OutgoingMentionView::new(mention, content))
            .collect())
    }

    pub fn link_mention(
        &self,
        source: &str,
        target: &str,
        start: usize,
    ) -> Result<bool, ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            LinkMention::new(FsNoteRepository, YamlDataFormat).execute(LinkMentionRequest {
                vault_root: self.vault()?,
                source: source.to_string(),
                target: target.to_string(),
                start,
            })?,
        )
    }

    pub fn query_base(&self, path: &str, view: Option<String>) -> Result<BaseTableView, ErrorView> {
        self.run_base(BaseSource::File(path.to_string()), path, view)
    }

    pub fn query_embedded_base(
        &self,
        note: &str,
        base: EmbeddedBaseView,
        view: Option<String>,
    ) -> Result<BaseTableView, ErrorView> {
        let source = match base {
            EmbeddedBaseView::File(path) => BaseSource::File(path),
            EmbeddedBaseView::Code(code) => BaseSource::Block(code),
        };
        self.run_base(source, note, view)
    }

    pub fn add_note_to_base(
        &self,
        base: &str,
        view: Option<String>,
        title: &str,
    ) -> Result<String, ErrorView> {
        let _exclusive = self.exclusive()?;
        let path =
            AddNoteToBase::new(FsNoteRepository, YamlDataFormat).execute(AddNoteToBaseRequest {
                vault_root: self.vault()?,
                base: base.to_string(),
                view,
                title: title.to_string(),
            })?;
        Ok(path.as_str().to_string())
    }

    pub fn edit_base_view(
        &self,
        path: &str,
        view: u32,
        edit: ViewEditView,
    ) -> Result<u32, ErrorView> {
        let _exclusive = self.exclusive()?;
        let shown =
            EditBaseView::new(FsNoteRepository, YamlDataFormat).execute(EditBaseViewRequest {
                vault_root: self.vault()?,
                path: path.to_string(),
                view: view as usize,
                edit: edit.into(),
            })?;
        Ok(u32::try_from(shown).unwrap_or(u32::MAX))
    }

    fn run_base(
        &self,
        source: BaseSource,
        this: &str,
        view: Option<String>,
    ) -> Result<BaseTableView, ErrorView> {
        let response = QueryBase::new(FsNoteRepository, YamlDataFormat, NotesClock).execute(
            QueryBaseRequest {
                vault_root: self.vault()?,
                source,
                this: this.to_string(),
                view,
            },
        )?;
        Ok(BaseTableView::from(response))
    }

    pub fn read_properties(&self, content: String) -> Result<NotePropertiesView, ErrorView> {
        let properties = ReadProperties::new(YamlDataFormat).execute(ReadPropertiesRequest {
            content: content.clone(),
        })?;
        Ok(NotePropertiesView::new(properties, &content))
    }

    pub fn write_properties(
        &self,
        content: String,
        properties: Vec<PropertyView>,
    ) -> Result<String, ErrorView> {
        Ok(WriteProperties.execute(WritePropertiesRequest {
            content,
            properties: properties
                .into_iter()
                .map(|property| (property.key, property.value.into()))
                .collect(),
        })?)
    }

    pub fn list_tags(&self) -> Result<Vec<TagView>, ErrorView> {
        let tags = ListTags::new(FsNoteRepository, YamlDataFormat).execute(ListTagsRequest {
            vault_root: self.vault()?,
        })?;
        Ok(tags.into_iter().map(TagView::from).collect())
    }

    pub fn list_workspaces(&self) -> Result<WorkspaceListView, ErrorView> {
        let list = ListWorkspaces::new(FsNoteRepository, YamlDataFormat).execute(
            ListWorkspacesRequest {
                vault_root: self.vault()?,
            },
        )?;
        Ok(WorkspaceListView::from(list))
    }

    pub fn save_workspace(
        &self,
        name: String,
        layout: WorkspaceLayoutView,
    ) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SaveWorkspace::new(FsNoteRepository, YamlDataFormat).execute(SaveWorkspaceRequest {
                vault_root: self.vault()?,
                name,
                panes: layout.panes.into_iter().map(Into::into).collect(),
                direction: layout.direction,
                active: layout.active as usize,
            })?,
        )
    }

    pub fn load_workspace(&self, name: String) -> Result<WorkspaceLayoutView, ErrorView> {
        let _exclusive = self.exclusive()?;
        let layout =
            LoadWorkspace::new(FsNoteRepository, YamlDataFormat).execute(LoadWorkspaceRequest {
                vault_root: self.vault()?,
                name,
            })?;
        Ok(WorkspaceLayoutView::from(layout))
    }

    pub fn delete_workspace(&self, name: String) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            DeleteWorkspace::new(FsNoteRepository, YamlDataFormat).execute(
                DeleteWorkspaceRequest {
                    vault_root: self.vault()?,
                    name,
                },
            )?,
        )
    }

    pub fn list_bookmarks(&self) -> Result<Vec<BookmarkView>, ErrorView> {
        let items =
            ListBookmarks::new(FsNoteRepository, YamlDataFormat).execute(ListBookmarksRequest {
                vault_root: self.vault()?,
            })?;
        Ok(items.into_iter().map(BookmarkView::from).collect())
    }

    pub fn add_bookmark(&self, bookmark: NewBookmarkView) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            AddBookmark::new(FsNoteRepository, YamlDataFormat).execute(AddBookmarkRequest {
                vault_root: self.vault()?,
                group: positions(&bookmark.group),
                kind: bookmark.kind,
                target: bookmark.target,
                subpath: bookmark.subpath,
                ctime: now_in_milliseconds(),
            })?,
        )
    }

    pub fn remove_bookmark(&self, position: &[u32]) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            RemoveBookmark::new(FsNoteRepository, YamlDataFormat).execute(
                RemoveBookmarkRequest {
                    vault_root: self.vault()?,
                    position: positions(position),
                },
            )?,
        )
    }

    pub fn move_bookmark(&self, from: &[u32], to: &[u32]) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            MoveBookmark::new(FsNoteRepository, YamlDataFormat).execute(MoveBookmarkRequest {
                vault_root: self.vault()?,
                from: positions(from),
                to: positions(to),
            })?,
        )
    }

    pub fn list_properties(&self) -> Result<Vec<PropertySummaryView>, ErrorView> {
        let summaries = ListProperties::new(FsNoteRepository, YamlDataFormat).execute(
            ListPropertiesRequest {
                vault_root: self.vault()?,
            },
        )?;
        Ok(summaries
            .into_iter()
            .map(PropertySummaryView::from)
            .collect())
    }

    pub fn set_note_property(
        &self,
        path: &str,
        key: &str,
        value: PropertyValueView,
    ) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SetNoteProperty::new(FsNoteRepository, YamlDataFormat).execute(
                SetNotePropertyRequest {
                    vault_root: self.vault()?,
                    path: path.to_string(),
                    key: key.to_string(),
                    value: value.into(),
                },
            )?,
        )
    }

    pub fn rename_property(&self, from: &str, to: &str) -> Result<u32, ErrorView> {
        let _exclusive = self.exclusive()?;
        let renamed = RenameProperty::new(FsNoteRepository, YamlDataFormat).execute(
            RenamePropertyRequest {
                vault_root: self.vault()?,
                from: from.to_string(),
                to: to.to_string(),
            },
        )?;
        Ok(u32::try_from(renamed).unwrap_or(u32::MAX))
    }

    pub fn properties_display(&self) -> Result<String, ErrorView> {
        let display = ReadPropertiesDisplay::new(FsNoteRepository, YamlDataFormat).execute(
            ReadPropertiesDisplayRequest {
                vault_root: self.vault()?,
            },
        )?;
        Ok(display.name().to_string())
    }

    pub fn set_properties_display(&self, mode: &str) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SetPropertiesDisplay::new(FsNoteRepository, YamlDataFormat).execute(
                SetPropertiesDisplayRequest {
                    vault_root: self.vault()?,
                    mode: mode.to_string(),
                },
            )?,
        )
    }

    pub fn editor_settings(&self) -> Result<EditorSettingsView, ErrorView> {
        let settings = ReadEditorSettings::new(FsNoteRepository, YamlDataFormat).execute(
            ReadEditorSettingsRequest {
                vault_root: self.vault()?,
            },
        )?;
        Ok(EditorSettingsView::from(settings))
    }

    pub fn set_editor_setting(&self, key: &str, enabled: bool) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SetEditorSetting::new(FsNoteRepository, YamlDataFormat).execute(
                SetEditorSettingRequest {
                    vault_root: self.vault()?,
                    key: key.to_string(),
                    enabled,
                },
            )?,
        )
    }

    pub fn files_and_links(&self) -> Result<FilesAndLinksView, ErrorView> {
        let files = ReadFilesAndLinks::new(FsNoteRepository, YamlDataFormat).execute(
            ReadFilesAndLinksRequest {
                vault_root: self.vault()?,
            },
        )?;
        Ok(FilesAndLinksView::from(files))
    }

    pub fn set_files_and_links(&self, settings: FilesAndLinksView) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SetFilesAndLinks::new(FsNoteRepository, YamlDataFormat).execute(
                SetFilesAndLinksRequest {
                    vault_root: self.vault()?,
                    new_file_location: settings.new_file_location,
                    new_file_folder: settings.new_file_folder,
                    link_format: settings.link_format,
                    markdown_links: settings.markdown_links,
                    attachment_folder: settings.attachment_folder,
                    excluded: settings.excluded,
                    trash: settings.trash,
                },
            )?,
        )
    }

    pub fn appearance(&self) -> Result<AppearanceView, ErrorView> {
        let settings = ReadAppearance::new(FsNoteRepository, YamlDataFormat).execute(
            ReadAppearanceRequest {
                vault_root: self.vault()?,
            },
        )?;
        Ok(AppearanceView::from(settings))
    }

    pub fn set_appearance(&self, appearance: AppearanceView) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SetAppearance::new(FsNoteRepository, YamlDataFormat).execute(SetAppearanceRequest {
                vault_root: self.vault()?,
                font_size: appearance.font_size,
                accent_color: appearance.accent_color,
                text_font: appearance.text_font,
                monospace_font: appearance.monospace_font,
                interface_font: appearance.interface_font,
                enabled_snippets: appearance.enabled_snippets,
            })?,
        )
    }

    pub fn read_snippet(&self, name: &str) -> Result<String, ErrorView> {
        Ok(
            ReadSnippet::new(FsNoteRepository).execute(ReadSnippetRequest {
                vault_root: self.vault()?,
                name: name.to_string(),
            })?,
        )
    }

    pub fn hotkeys(&self) -> Result<Vec<CommandHotkeysView>, ErrorView> {
        let commands =
            ReadHotkeys::new(FsNoteRepository, YamlDataFormat).execute(ReadHotkeysRequest {
                vault_root: self.vault()?,
            })?;
        Ok(commands.into_iter().map(CommandHotkeysView::from).collect())
    }

    pub fn set_hotkeys(
        &self,
        command: &str,
        hotkeys: Option<Vec<HotkeyView>>,
    ) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SetHotkeys::new(FsNoteRepository, YamlDataFormat).execute(SetHotkeysRequest {
                vault_root: self.vault()?,
                command: command.to_string(),
                hotkeys: hotkeys.map(|hotkeys| hotkeys.into_iter().map(Into::into).collect()),
            })?,
        )
    }

    pub fn pinned_commands(&self) -> Result<Vec<String>, ErrorView> {
        Ok(
            ReadPinnedCommands::new(FsNoteRepository, YamlDataFormat).execute(
                ReadPinnedCommandsRequest {
                    vault_root: self.vault()?,
                },
            )?,
        )
    }

    pub fn set_pinned_commands(&self, ids: Vec<String>) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SetPinnedCommands::new(FsNoteRepository, YamlDataFormat).execute(
                SetPinnedCommandsRequest {
                    vault_root: self.vault()?,
                    ids,
                },
            )?,
        )
    }

    pub fn set_property_type(&self, name: &str, kind: &str) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SetPropertyType::new(FsNoteRepository, YamlDataFormat).execute(
                SetPropertyTypeRequest {
                    vault_root: self.vault()?,
                    name: name.to_string(),
                    kind: kind.to_string(),
                },
            )?,
        )
    }

    pub fn resolve_links(
        &self,
        targets: Vec<String>,
        from: Option<String>,
    ) -> Result<Vec<ResolvedLinkView>, ErrorView> {
        let links = ResolveLinks::new(FsNoteRepository).execute(ResolveLinksRequest {
            vault_root: self.vault()?,
            targets,
            from,
        })?;
        Ok(links.into_iter().map(ResolvedLinkView::from).collect())
    }

    pub fn list_outgoing_links(
        &self,
        from: String,
        text: String,
    ) -> Result<Vec<ResolvedLinkView>, ErrorView> {
        let links = ListOutgoingLinks::new(FsNoteRepository).execute(ListOutgoingLinksRequest {
            vault_root: self.vault()?,
            from,
            text,
        })?;
        Ok(links.into_iter().map(ResolvedLinkView::from).collect())
    }

    pub fn write_link(&self, from: &str, target: &str, embed: bool) -> Result<String, ErrorView> {
        Ok(
            WriteLink::new(FsNoteRepository, YamlDataFormat).execute(WriteLinkRequest {
                vault_root: self.vault()?,
                from: from.to_string(),
                target: target.to_string(),
                embed,
            })?,
        )
    }

    pub fn resolve_files(
        &self,
        targets: Vec<String>,
        from: Option<String>,
    ) -> Result<Vec<ResolvedLinkView>, ErrorView> {
        let files = ResolveFiles::new(FsNoteRepository).execute(ResolveFilesRequest {
            vault_root: self.vault()?,
            targets,
            from,
        })?;
        Ok(files.into_iter().map(ResolvedLinkView::from).collect())
    }

    pub fn save_attachment(
        &self,
        note: &str,
        file_name: &str,
        content: Vec<u8>,
    ) -> Result<AttachmentView, ErrorView> {
        let _exclusive = self.exclusive()?;
        let saved = SaveAttachment::new(FsNoteRepository, YamlDataFormat).execute(
            SaveAttachmentRequest {
                vault_root: self.vault()?,
                note: note.to_string(),
                file_name: file_name.to_string(),
                content,
            },
        )?;
        Ok(saved.into())
    }

    pub fn open_daily_note(
        &self,
        date: &str,
        hour: u32,
        minute: u32,
    ) -> Result<FollowedLinkView, ErrorView> {
        self.open_dated_note(DAILY_NOTE, date, (hour, minute))
    }

    pub fn create_unique_note(
        &self,
        date: &str,
        hour: u32,
        minute: u32,
    ) -> Result<FollowedLinkView, ErrorView> {
        self.open_dated_note(UNIQUE_NOTE, date, (hour, minute))
    }

    fn open_dated_note(
        &self,
        kind: DatedNoteKind,
        date: &str,
        time: (u32, u32),
    ) -> Result<FollowedLinkView, ErrorView> {
        let _exclusive = self.exclusive()?;
        let note = OpenDatedNote::new(FsNoteRepository, YamlDataFormat, kind).execute(
            OpenDatedNoteRequest {
                vault_root: self.vault()?,
                date: date.to_string(),
                time,
            },
        )?;
        Ok(FollowedLinkView {
            path: note.path.as_str().to_string(),
            created: note.created,
        })
    }

    pub fn list_templates(&self) -> Result<Vec<String>, ErrorView> {
        let templates =
            ListTemplates::new(FsNoteRepository, YamlDataFormat).execute(ListTemplatesRequest {
                vault_root: self.vault()?,
            })?;
        Ok(templates
            .into_iter()
            .map(|path| path.as_str().to_string())
            .collect())
    }

    pub fn insert_template(
        &self,
        insertion: TemplateInsertionView,
    ) -> Result<InsertedTemplateView, ErrorView> {
        let inserted = InsertTemplate::new(FsNoteRepository, YamlDataFormat).execute(
            InsertTemplateRequest {
                vault_root: self.vault()?,
                template: insertion.template,
                note: insertion.note,
                content: insertion.content,
                at: usize::try_from(insertion.at).unwrap_or(usize::MAX),
                date: insertion.date,
                time: (insertion.hour, insertion.minute),
            },
        )?;
        Ok(InsertedTemplateView {
            content: inserted.content,
            cursor: u32::try_from(inserted.cursor).unwrap_or(u32::MAX),
        })
    }

    pub fn follow_link(
        &self,
        target: &str,
        from: Option<String>,
    ) -> Result<FollowedLinkView, ErrorView> {
        let _exclusive = self.exclusive()?;
        let followed =
            FollowLink::new(FsNoteRepository, YamlDataFormat).execute(FollowLinkRequest {
                vault_root: self.vault()?,
                target: target.to_string(),
                from,
            })?;
        Ok(followed.into())
    }

    pub fn repository_status(&self) -> Result<RepositoryStatusView, ErrorView> {
        let state =
            GetRepositoryStatus::new(Git2VersionControl).execute(GetRepositoryStatusRequest {
                working_directory: self.vault()?,
            })?;
        Ok(state.into())
    }

    pub fn synchronize(&self) -> Result<SyncReportView, ErrorView> {
        let _exclusive = self.exclusive()?;
        let report = SynchronizeVault::new(
            Git2VersionControl,
            &self.credentials,
            &self.clock,
            &self.device,
        )
        .execute(SynchronizeVaultRequest {
            working_directory: self.vault()?,
        })?;
        Ok(report.into())
    }

    pub fn list_branches(&self) -> Result<BranchListView, ErrorView> {
        let list = ListBranches::new(Git2VersionControl, &self.credentials).execute(
            ListBranchesRequest {
                working_directory: self.vault()?,
            },
        )?;
        Ok(list.into())
    }

    pub fn switch_branch(&self, branch: &str) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            SwitchBranch::new(Git2VersionControl, &self.credentials, &self.device).execute(
                SwitchBranchRequest {
                    working_directory: self.vault()?,
                    branch: branch.to_string(),
                },
            )?,
        )
    }

    pub fn init_repository(&self) -> Result<(), ErrorView> {
        let _exclusive = self.exclusive()?;
        Ok(
            InitRepository::new(Git2VersionControl).execute(InitRepositoryRequest {
                working_directory: self.vault()?,
            })?,
        )
    }

    pub fn connect_remote(&self, url: &str) -> Result<(), ErrorView> {
        Ok(
            ConnectRemote::new(Git2VersionControl).execute(ConnectRemoteRequest {
                working_directory: self.vault()?,
                url: url.to_string(),
            })?,
        )
    }

    pub fn clone_repository(&self, url: &str, parent: &str) -> Result<VaultView, ErrorView> {
        let name = RemoteUrl::parse(url)
            .map_err(|_| ErrorView::with(ErrorCode::InvalidUrl, "url", url))?
            .repository_name();
        let destination = Path::new(parent).join(name);
        let destination_text = destination.display().to_string();
        if destination.exists() {
            return Err(ErrorView::with(
                ErrorCode::AlreadyExists,
                "path",
                destination_text,
            ));
        }
        CloneRepository::new(Git2VersionControl, &self.credentials).execute(
            CloneRepositoryRequest {
                url: url.to_string(),
                working_directory: destination_text.clone(),
            },
        )?;
        self.open_vault(&destination_text)
    }

    pub fn note_history(&self, path: &str) -> Result<Vec<RevisionView>, ErrorView> {
        let revisions =
            ListNoteHistory::new(Git2VersionControl).execute(ListNoteHistoryRequest {
                working_directory: self.vault()?,
                path: path.to_string(),
                limit: HISTORY_LIMIT,
            })?;
        Ok(revisions.into_iter().map(RevisionView::from).collect())
    }

    pub fn note_revision(&self, path: &str, commit: &str) -> Result<String, ErrorView> {
        let bytes = ReadNoteRevision::new(Git2VersionControl).execute(ReadNoteRevisionRequest {
            working_directory: self.vault()?,
            path: path.to_string(),
            commit: commit.to_string(),
        })?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn store_access_token(&self, token: &str) -> Result<(), ErrorView> {
        Ok(
            StoreAccessToken::new(&self.credentials).execute(StoreAccessTokenRequest {
                token: token.to_string(),
            })?,
        )
    }

    pub fn has_access_token(&self) -> Result<bool, ErrorView> {
        Ok(CheckAccessToken::new(&self.credentials).execute(())?)
    }

    pub fn preferences(&self) -> Result<PreferencesView, ErrorView> {
        Ok(GetPreferences::new(&self.preferences).execute(())?.into())
    }

    pub fn update_preferences(
        &self,
        locale: Option<String>,
        theme: &str,
        auto_sync_minutes: u32,
    ) -> Result<PreferencesView, ErrorView> {
        let preferences =
            UpdatePreferences::new(&self.preferences).execute(UpdatePreferencesRequest {
                locale,
                theme: theme.to_string(),
                auto_sync_minutes,
            })?;
        Ok(preferences.into())
    }

    pub fn remember_command(&self, id: &str) -> Result<PreferencesView, ErrorView> {
        let preferences = RememberCommand::new(&self.preferences)
            .execute(RememberCommandRequest { id: id.to_string() })?;
        Ok(preferences.into())
    }

    pub fn forget_vault(&self, path: &str) -> Result<PreferencesView, ErrorView> {
        let preferences = ForgetVault::new(&self.preferences).execute(ForgetVaultRequest {
            path: path.to_string(),
        })?;
        Ok(preferences.into())
    }

    /// Deletes a vault folder kept by the app in `container` (mobile app storage),
    /// closing it if it is open and forgetting it. A folder already gone is just forgotten.
    pub fn delete_vault(
        &self,
        path: &str,
        container: Option<&str>,
    ) -> Result<PreferencesView, ErrorView> {
        let container =
            container.ok_or_else(|| ErrorView::with(ErrorCode::InvalidPath, "path", path))?;
        let _exclusive = self.exclusive()?;
        match DeleteVault::new(FsNoteRepository).execute(DeleteVaultRequest {
            vault_root: path.to_string(),
            container: container.to_string(),
        }) {
            Ok(()) | Err(NotesError::VaultNotFound) => {}
            Err(error) => return Err(error.into()),
        }
        let mut open = self.vault.lock().map_err(poisoned)?;
        if open.as_deref() == Some(path) {
            *open = None;
        }
        drop(open);
        self.forget_vault(path)
    }

    fn vault(&self) -> Result<String, ErrorView> {
        self.vault
            .lock()
            .map_err(poisoned)?
            .clone()
            .ok_or_else(|| ErrorView::new(ErrorCode::VaultNotOpen))
    }

    fn exclusive(&self) -> Result<MutexGuard<'_, ()>, ErrorView> {
        self.exclusive.lock().map_err(poisoned)
    }
}

fn poisoned<T>(_: std::sync::PoisonError<T>) -> ErrorView {
    ErrorView::unexpected("lock poisoned")
}

fn positions(raw: &[u32]) -> Vec<usize> {
    raw.iter()
        .map(|index| usize::try_from(*index).unwrap_or(usize::MAX))
        .collect()
}

fn now_in_milliseconds() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as f64)
        .unwrap_or_default()
}
