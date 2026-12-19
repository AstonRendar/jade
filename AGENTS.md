# AGENTS.md — Jade

Guide for any agent (or human) working on this repository. It records decisions already
made. Do not change a decision here without the maintainer's approval; if a task seems to
require it, stop and ask.

**Everything in the repository is written in English**: code, identifiers, tests, Gherkin
features, commit messages, documentation. The only non-English content is the UI
translations in `locales/`.

## 1. Product

Jade is a Markdown notes app (an Obsidian-style vault) whose storage and sync are a
**Git repository**, typically on GitHub. One codebase ships to Linux, macOS, Windows,
Android and iOS. Platform priority: **macOS desktop, Ubuntu desktop, Android**; Windows
and iOS come later.

Goals:
- Git is the core, not an add-on: automatic commit/pull/push, per-note history, safe
  conflict handling, all without the user needing to know Git.
- Full format compatibility with Obsidian vaults: a vault opens in both apps.
- UI available in English, Spanish, Simplified Chinese and Catalan.

Non-goals (do not implement unless the maintainer asks): plugin system, Obsidian
Publish and Obsidian Sync; pull requests, issues, Actions or any GitHub feature beyond
the repository itself; real-time collaboration; proprietary sync services.

Licence: **GPL-3.0-only**. Public repository: `AstonRendar/jade`.

## 2. Workflow

For every task, in this order:

1. **Analysis** — read the affected code and understand the context and implications
   before touching anything. If anything is ambiguous, ask.
2. **Proposal** — describe the approach (affected contexts, layers, new types, tests) and
   wait for confirmation before writing code.
3. **Tests first (TDD)** — write the tests that specify the expected behaviour and run
   them to see them fail. Unit tests for domain and application logic; Gherkin features
   for complete flows.
4. **Implementation** — the minimum code that makes the tests pass, then refactor with
   the tests green.
5. **Verification** — run the full suite (`make check`, §10) and confirm every test
   passes, including pre-existing ones, and coverage thresholds hold.
6. **Documentation** — if the change affects architecture, data flow, conventions or
   the command contract, update `AGENTS.md` and `README.md`.
7. **Commits** — small, ordered and self-contained: tests pass at every commit (e.g. value
   object, then port, then use case, then adapter, then entry point). Commit often.
   Short messages in English following Conventional Commits; anything that is code
   (types, functions, paths, keys) goes in backticks. **No authorship or co-authorship
   annotations of any kind** (no `Co-Authored-By`, no "Generated with…").

Pending work is tracked as GitHub issues, never as `TODO` comments in the code.

## 3. Stack

| Layer | Choice |
|---|---|
| Shell | Tauri 2 (desktop + mobile) |
| Core | Rust stable, edition 2021, Cargo workspace |
| Git | `git2` (libgit2), features `https`, `vendored-libgit2`, `vendored-openssl`; no SSH |
| Secrets | `keyring-core` with the native store of each platform: Keychain (macOS/iOS), Secret Service (Linux), Credential Manager (Windows), SharedPreferences encrypted with the Android Keystore (Android) |
| TLS on Android | `openssl-sys` + `libgit2-sys` (Android only): the vendored OpenSSL is built without file access, so `SystemCertificates` loads the system root certificates into libgit2 from memory at startup |
| File watching | `notify` |
| Unicode | `unicode-normalization` |
| Regular expressions | `regex` (domain: `/pattern/flags` in Bases expressions — decision of 2026-12-06) |
| Local time | `chrono` (infrastructure only: `Clock` adapter) |
| Device name | `gethostname` (infrastructure only: `DeviceInfo` adapter) |
| System trash | `trash` (infrastructure only, desktop: `OsTrash` adapter) — decision of 2026-12-08 |
| Native dialogs | `tauri-plugin-dialog` (folder picker) |
| `jade://` links | `tauri-plugin-deep-link` (decision of 2026-12-07): the `jade` scheme on desktop and mobile, registered at startup on Linux and Windows |
| Vault files in the WebView | Tauri's asset protocol (`protocol-asset`); the open vault is added to its scope when it is opened, created or cloned |
| Errors | `thiserror` |
| HTTP | `reqwest` (blocking, rustls) — only when an adapter needs HTTP (decision of 2026-11-22) |
| Serialisation | `serde`, `serde_json` (view models and persistence adapters only) |
| YAML | `yaml-rust2` (infrastructure only: `YamlDataFormat` reads frontmatter and `.base` files) — decision of 2026-11-23 |
| Logging | `tracing` |
| Rust tests | `cargo test`, `mockall`, `cucumber` (Gherkin), `tempfile`, `cargo-llvm-cov` |
| TS types from Rust | `ts-rs`, generated into `src/shared/bindings/` and committed |
| Frontend | React 19 + TypeScript (strict) + Vite |
| State | Zustand |
| Editor | CodeMirror 6 (`@codemirror/lang-markdown`; `@codemirror/lang-yaml` for the frontmatter in source mode); `@replit/codemirror-vim`, imported only when Vim keys are on (decision of 2026-12-07) |
| Preview | markdown-it (`html: false`) with custom rules for wikilinks and embeds, callouts (foldable, Obsidian kinds and aliases), task lists, `==highlights==`, `%%comments%%`, `#tags` and `$math$`; `markdown-it-footnote` for footnotes (decision of 2026-12-07) |
| Math | `katex` (decision of 2026-12-07) |
| Diagrams | `mermaid`, imported lazily when a note has a ` ```mermaid ` block (decision of 2026-12-07) |
| i18n | i18next + react-i18next |
| Styling | CSS Modules + CSS custom properties (light/dark) |
| Frontend tests | Vitest + React Testing Library + `@tauri-apps/api/mocks`, coverage v8 |
| Lint/format | rustfmt, clippy (`-D warnings`), ESLint, Prettier, `tsc --noEmit` |

Do not add dependencies outside this table without approval; propose them with a
justification.

## 4. Architecture — Domain-Driven Design

### 4.1 Bounded contexts

| Context | Responsibility |
|---|---|
| `notes` | Vault contents: notes, folders, paths, wikilinks and their resolution, backlinks, search, properties and Bases |
| `sync` | Versioning and synchronisation: repository lifecycle, commits, remote, merge and conflict policy, note history, credentials |
| `preferences` | App preferences: language, theme, auto-sync interval, recent vaults |

Contexts do not import each other. Each one models what it needs with its own types
(e.g. `notes` has `VaultRoot`, `sync` has `WorkingDirectory`); the composition root
translates between them with primitives. Cross-context reactions (e.g. "notes changed →
schedule sync") are wired in the composition root, not inside a context.

### 4.2 Layers — absolute rule

Each context is one crate under `crates/` that contains **only** these three folders in
`src/`:

```
crates/notes/src/
├── domain/           # Pure business logic
├── application/      # Use cases
└── infrastructure/   # Adapters: implementations of domain ports
```

No other folder exists inside a context. If something does not fit, the design must be
reconsidered. `lib.rs` only declares the three modules.

- **domain** — entities, value objects, domain services, domain events, ports (traits)
  and domain errors. **Allowed dependencies: `std`, `thiserror`,
  `unicode-normalization`, `regex` (Bases regular expressions, decision of 2026-12-06). Nothing else** — no `serde`, no `tauri`, no `git2`, no
  `std::fs`, no `std::time::SystemTime::now` (time comes through a `Clock` port).
  Derives limited to `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`.
- **application** — use cases. Each one receives a request DTO and returns a response
  DTO, and depends only on domain types and ports (generic over the port traits).
  No I/O, no framework.
- **infrastructure** — concrete implementations of domain ports: `FsNoteRepository`,
  `Git2VersionControl`, `KeyringCredentialStore`, `JsonFilePreferencesRepository`,
  `SystemClock`, `HostnameDeviceInfo`.

The **architecture test** (`crates/shared/tests/architecture.rs`) scans every crate in
the workspace and fails if `src/` contains anything other than `lib.rs` and the three
layers, if `domain/` or `application/` reference a dependency outside the allowed list
or I/O from `std` (`fs`, `net`, `process`, `env`, `thread`, `time::SystemTime`), or if a
layer reaches an outer one (`domain` → `application`/`infrastructure`, `application` →
`infrastructure`).

`crates/shared/` is **not a context**: it holds purely technical code that several
contexts need identically (e.g. the `UseCase` trait). It has the same layers, never
imports from a context and contains no business concepts.

### 4.3 Application shell (`src-tauri/`)

`src-tauri/` is the **composition root and entry point**, the equivalent of a framework
kernel plus controllers:
- builds the infrastructure adapters and injects them into the use cases;
- exposes Tauri commands — thin functions that map a serialisable input to a use-case
  request, run it (blocking work through `spawn_blocking`) and map the response or
  error to a serialisable view model (`ts-rs` lives **only** here; `serde` only here and in
  infrastructure adapters that persist documents);
- maps every application error to an `ErrorCode` for the frontend (§4.7);
- wires cross-context reactions and the auto-sync scheduler.

Inside it:
- `wiring.rs` — the `Jade` facade: holds the open vault and the exclusive lock shared
  by note writes and sync, runs the use cases of every context and returns view models
  or `ErrorView`. It is generic over the credential store, clock, device and system trash so it can be
  tested with real repositories and in-memory doubles. Cross-context reactions live
  here (opening a vault remembers it; cloning opens the clone).
- `commands/` — one async Tauri command per facade method, `<context>_<action>`, run
  through `spawn_blocking`. No logic.
- `view_models.rs`, `errors.rs` — `serde` + `ts-rs` types; `cargo test` regenerates
  `src/shared/bindings/*.ts` (CI fails if they are not committed).
- `watcher.rs` — `notify` watcher on the open vault, debounced, emits
  `notes://changed` with visible vault-relative paths.
- `platform.rs` — what the platform allows: desktop opens any folder; mobile keeps vaults
  in `<app data>/vaults` (decision of 2026-11-22) and only creates or clones them there.
- `scheduler.rs` — background thread that runs the sync when the auto-sync interval
  elapses and the vault is a repository.

It contains no business logic.

### 4.4 Repository layout

```
jade/
├─ AGENTS.md  CLAUDE.md  LICENSE  README.md  Makefile
├─ Cargo.toml                    # workspace
├─ crates/
│  ├─ shared/   src/{domain,application,infrastructure}
│  ├─ notes/    src/{domain,application,infrastructure}  tests/
│  ├─ sync/     src/{domain,application,infrastructure}  tests/
│  └─ preferences/ …
├─ src-tauri/                    # composition root + Tauri commands
│  ├─ src/{main.rs, lib.rs, wiring.rs, commands/, view_models.rs, errors.rs,
│  │       watcher.rs, scheduler.rs}
│  ├─ tests/{unit/, functional/, features/}   # facade flows across contexts
│  ├─ capabilities/  icons/  tauri.conf.json
├─ src/                          # frontend, mirrors the contexts
│  ├─ notes/  sync/  preferences/
│  │   └─ {ui/, store/, gateway/}   # gateway = the only code calling invoke()/listen()
│  ├─ workspace/                 # composes the contexts: Workspace, WelcomeScreen, AppShell
│  ├─ shared/ {ui/, gateway/, bindings/, i18n/, testing/}
│  ├─ locales/{en,es,zh-CN,ca}.json
│  └─ main.tsx
└─ .github/workflows/
```

### 4.5 Modelling rules

- **Always-valid, immutable value objects** with private fields and named constructors
  that validate: `NotePath::parse(&str) -> Result<NotePath, InvalidNotePathError>`.
  Invalid states are unrepresentable after construction.
- **Entities and aggregates** expose behaviour, not setters. Identity is explicit.
- **Ports** are traits named after the concept with no suffix (`NoteRepository`,
  `VersionControl`, `CredentialStore`, `Clock`). Implementations carry the technology
  in their name (`FsNoteRepository`, `Git2VersionControl`).
- **Errors** are enums whose names end in `Error`, one per module that raises them.
  Domain errors describe business rules; infrastructure errors wrap the technical cause.
  When all the use cases of a context fail in the same ways, they may share one
  application error (`notes::application::error::NotesError`) instead of one per use case.
- **Secrets** (`AccessToken`) implement `Debug` redacted and are never logged.
- **Use cases** implement `shared::application::UseCase` (`type Request`,
  `type Response`, `type Error`, `fn execute`). One use case per file, named as an
  imperative (`SaveNote`, `SynchronizeVault`).
- **No comments.** Extract private functions with meaningful names instead. Doc
  comments only on public items whose contract is not obvious from the signature.
- **Folders inside layers**: `domain/{value_object, service, port}` (plus `model/` for
  entities and aggregates when a context has them); `application/` holds one module per
  use case, with its request, response and error types next to it.
- **Use-case requests carry primitives** (strings, numbers); the use case parses them
  into value objects, so validation failures are use-case errors.

### 4.6 Domain map

**`notes`**
- Value objects: `VaultRoot`, `VaultPath` (any vault-relative path: `/`-separated, NFC,
  no `..`/absolute/empty components), `NotePath` (a `VaultPath` whose file name ends in
  `.md`; title derived from the file name), `WikiLink` (target, heading, alias, embed
  flag), `SearchQuery` (Obsidian's search syntax: words, `"phrases"`, `/regex/`, `-` to
  exclude, `OR`, parentheses, `file:`, `path:`, `content:`, `line:`, `block:`, `section:`,
  `tag:`/`#tag`, `task:`, `task-todo:`, `task-done:`, `[property]` and `[property:value]`;
  Unicode- and case-insensitive unless `match-case:`), `Data` (a parsed
  YAML document: null, boolean, number, text, list, map), `Expression` (the Bases
  expression language, parsed with operator precedence), `PropertyType` (Obsidian's
  property types, read from `.obsidian/types.json` or inferred from the value),
  `PropertiesDisplay` (Obsidian's `propertiesInDocument`: visible, hidden or source),
  `EditorSettings` (Obsidian's `spellcheck`, on by default, `vimMode`, off by default, and
  `livePreview`, on by default),
  `Hotkey` (Obsidian's modifiers `Mod`, `Ctrl`, `Meta`, `Shift`, `Alt`, sorted and deduplicated,
  and a key),
  `AttachmentFolder` (Obsidian's `attachmentFolderPath`: vault root, the note's folder,
  a subfolder of it or a fixed folder), `FilesAndLinks` (Obsidian's "Files and links" keys of
  `app.json`: `NewFileLocation` — root, the current note's folder or a fixed folder —,
  `LinkFormat` — shortest, relative or absolute —, `useMarkdownLinks`, the attachment folder,
  `userIgnoreFilters` and `TrashOption` — system trash, `.trash` or permanent), `Appearance`
  (Obsidian's `appearance.json`: `baseFontSize` 10–30, `accentColor` as `#rgb`/`#rrggbb` or none,
  text, monospace and interface fonts, `enabledCssSnippets`), `ExcludedFiles`
  (`userIgnoreFilters`: path prefixes, or regular expressions between slashes).
- Model: `Note` (path + content), `Bookmarks` (Obsidian's `.obsidian/bookmarks.json`: files,
  headings, folders, searches and groups, addressed by position; unknown kinds and fields are
  kept), `Workspaces` (Obsidian's `.obsidian/workspaces.json`: named layouts of the main
  area — splits flattened into panes, each tabs group with its files, current tab and `stacked`
  flag; side panels and unknown keys kept), `Canvas` (a JSON Canvas `.canvas` file: text, file,
  link and group nodes with position, size and colour, and edges between them, optionally from
  and to a side; ids are unique and edges join existing nodes; keys Jade does not know are kept
  per node and edge id), `FileRecord` (a vault file with its metadata and, for
  notes, properties, tags and link targets), `Base` (global filters, formulas, display
  names and views; an empty base gets one table of file names), `BaseTable` (columns
  and rows of typed `Cell`s), `BaseDocument` (a `.base` file as data: reads each view's
  settings and adds, configures, duplicates or deletes views, keeping keys it does not
  manage and nested filters untouched; the last view cannot be deleted), `Snapshot` (a local
  copy of a note: its path and when it was taken).
- Domain services: `WikiLinkParser` (wikilinks and Markdown links to vault files —
  `[text](path)`, percent-decoded, web addresses and `#anchors` left out —; ignores links in fenced
  and inline code),
  `LinkResolver` (an index built once per operation over the note paths: exact path, then
  name or partial path, case-insensitive, shortest path wins on ambiguity; `resolve_from` first
  reads the target from the linking note's folder, and only there for `./` and `../`), `BacklinkFinder`, `NoteSearch` (title and line hits, capped),
  `LinkRewriter` (points links at moved notes, keeping headings, aliases and embeds, Markdown
  links percent-encoded and relative paths relative, also those of a note that moved;
  keeps the link text when it still resolves, uses the title when it is unambiguous
  and the path otherwise), `LinkWriter` (new links as "Files and links" says: shortest,
  relative or absolute path, wikilinks without `.md` and with the text as alias when it differs,
  or Markdown links percent-encoded with it), `Frontmatter` (splits the YAML block from the body),
  `YamlWriter` (block YAML Obsidian reads, quoting text that YAML would read as something
  else), `FrontmatterWriter` (writes properties back through `YamlWriter`; an empty list
  of properties removes the block),
  `FileResolver` (any vault file by exact path, name or partial path, shortest path
  first, notes also without `.md`: embeds and images), `TemplateRenderer` (`{{title}}`, `{{date}}` and `{{time}}`, with optional
  moment formats and configurable defaults), `TagParser` (inline `#tags`,
  nested, outside code), `FileCatalog` (builds
  `FileRecord`s), `ExpressionEvaluator` (`file.*`, `note.*`, bare properties, `this`,
  `formula.*`, global functions and methods per type, `now()`/`today()` and dates shifted by
  durations such as `"1 week"` (`Duration`), regular expressions (`/x/i.matches()`, `replace` and `split`), lists summarised with `sum()`, `mean()`, `median()`,
  `stddev()`, `min()` and `max()`), `BaseQuery` (filters, `groupBy` with
  its direction, sort keys inside each group, empty values last, limit, columns, column summaries (built-in
  or the base's own `summaries` formulas over `values`), the card image and layout),
  `ColumnSummary` (Obsidian's built-in summaries over the cells of a column),
  `NoteDefaultsReader` (the folder, properties and tags a view's `and` filters require of
  every row: `property == value`, `file.inFolder()`, `file.hasTag()`), `SnapshotPolicy`
  (Obsidian's file recovery defaults: one snapshot per note every 5 minutes at most, kept 7 days).
- Ports: `NoteRepository` (`list_files` names the files of one folder, hidden ones included, for
  `.obsidian/snippets`), `DataFormat` (adapter `YamlDataFormat`), `SnapshotStore` (adapter
  `FsSnapshotStore`: `<app data>/snapshots/<encoded vault root>/<note path>/<taken at>.md`, outside
  the vault and never synced), `SystemTrash` (adapter `OsTrash`: the
  desktop's trash; mobile systems have none), `Clock` (local wall-clock
  milliseconds read as UTC, like dates in notes; adapter `SystemClock`). Watching the vault for external changes is a shell concern
  (`src-tauri/src/watcher.rs`), not part of the domain.
- Use cases: `WriteLink` (a new link from a note to a vault file, for the editor), `CreateBase` (a `.base` file with one table view),
  `CreateCanvas` (an empty `.canvas` file), `ReadCanvas`, `SaveCanvas` (replaces the nodes and
  edges, keeping each one's unknown keys), `ListWorkspaces`, `SaveWorkspace` (replaces the
  workspace's main area and makes it active), `LoadWorkspace` (makes it active),
  `DeleteWorkspace`, `ListBookmarks`, `AddBookmark`, `RemoveBookmark`, `MoveBookmark` (before a
  position or at the end of a group), `OpenVault`, `CreateVault` (a new folder inside a parent), `DeleteVault` (only a
  vault directly inside a given container: the app storage on mobile), `ListVaultEntries`, `ReadNote`, `SaveNote`, `CreateNote` (without a folder, where
  `newFileLocation` says, next to the note it was asked from for `current`),
  `CreateFolder`, `RenameEntry` (always updates links to the moved notes in the whole
  vault — decision of 2026-11-22), `DeleteEntry` (where `trashOption` says: the system trash —
  or `.trash` when there is none —, the vault's `.trash` folder with a free name, or for good), `SearchNotes` (the notes the query matches, excluded files left out, with their lines that
  contain a searched term, or their title; sorted by `SearchOrder`: name, modified or created time), `MergeNote` (appends a note's body to another, joins their properties,
  points its links to the other and deletes it), `FindBacklinks`,
  `FindUnlinkedMentions` (whole-word mentions of the title in notes that are not excluded, ignoring case, outside
  frontmatter, code and links), `LinkMention` (turns one into a link written by `LinkWriter`, with the mentioned text; `false`
  when it is no longer there),
  `FindOutgoingMentions` (titles of other notes named in a note's text, longest first,
  with the link that would replace each),
  `ResolveLinks`, `ListOutgoingLinks` (the notes a text links to, wikilinks and Markdown links,
  attachments left out, for the outgoing links panel), `FollowLink` (creates the note if missing: where the link points when it names
  a folder, else where new notes go), `TakeSnapshot` (after every save
  through the app, best effort: skipped within the interval or when unchanged, and deletes the
  note's expired snapshots), `ListSnapshots` (by note path, newest first), `ReadSnapshot`, `QueryBase` (one view of a
  `.base` file or a ` ```base ` code block over every file in the vault, with `this` the file
  it is shown in: the base itself or the note embedding it; malformed notes count without properties),
  `AddNoteToBase` (a note the view shows: in the folder its filters require, or next to
  the base, with the properties and tags they require),
  `EditBaseView` (changes one view of a `.base` file and returns the view to show),
  `ReadProperties` (the frontmatter of a text and where its body starts; malformed YAML
  is reported and left in the body), `WriteProperties` (rejects blank or repeated
  names), `ListProperties` (every property in the vault with its type, count and the
  values used, for suggestions), `ListTags` (every tag of the vault with the notes that use it; case variants count
  as one), `ListTemplates` (notes in the folder of Obsidian's `.obsidian/templates.json`),
  `InsertTemplate` (renders a template with that file's date and time formats, inserts its
  body at the cursor and adds its properties to the note's, joining lists), `OpenDatedNote` (today's note from Obsidian's `.obsidian/daily-notes.json`, or a unique
  note named after the minute from `.obsidian/zk-prefixer.json`: folder, date format and
  template; created once), `ReadPropertiesDisplay`, `SetPropertiesDisplay` (`propertiesInDocument` in
  `.obsidian/app.json`, keeping its other settings), `ReadEditorSettings`, `SetEditorSetting`
  (`spellcheck`, `vimMode` or `livePreview` in `.obsidian/app.json`), `ReadAppearance` (with the snippets of `.obsidian/snippets`), `SetAppearance` (the keys
  above, keeping the others), `ReadSnippet` (one snippet's CSS), `ReadFilesAndLinks`, `SetFilesAndLinks`
  (writes every "Files and links" key of `app.json`, keeping the others; unknown options and a
  new-note folder outside the vault are refused), `ReadHotkeys`, `SetHotkeys` (one command's
  entry in `.obsidian/hotkeys.json`: an empty list unbinds it, none removes it to restore its
  default; the other commands are kept), `ReadPinnedCommands`, `SetPinnedCommands`
  (`pinned` in `.obsidian/command-palette.json`, deduplicated, keeping its other settings), `RenameProperty` (in every note that has it and not the new name yet), `SetNoteProperty` (one property of a note, from a base view; computed `file.*` and
  `formula.*` keys are refused), `ResolveFiles`, `SaveAttachment` (writes pasted or
  dropped files into the attachment folder read from `.obsidian/app.json`, adding ` 1`,
  ` 2`… to taken names, and returns its embed written by `LinkWriter`). `.obsidian/` is only written in `types.json`, `bookmarks.json`, `workspaces.json`, `appearance.json`, the
  `propertiesInDocument`, `spellcheck`, `vimMode`, `livePreview` and "Files and links" keys of `app.json`, `hotkeys.json` and the
  `pinned` key of `command-palette.json`.

Wikilink parsing and resolution exist **only in Rust**. The frontend asks the core
(`ResolveLinks`) instead of reimplementing them.

**`sync`**
- Value objects: `WorkingDirectory`, `TrackedPath` (repository-relative path),
  `RemoteUrl` (normalises SSH forms to HTTPS for network use; `file://` kept for local
  remotes), `BranchName`, `CommitId`, `CommitMessage` (`Sync from <device>`,
  `Merge remote changes`), `DeviceName`, `AccessToken`, `SyncInterval`, `Timestamp`
  (local wall-clock minute, supplied by `Clock`), `ConflictCopyName`
  (`Name (conflict YYYY-MM-DD HHMM).ext`, numbered ` 2`, ` 3`… when taken).
- Domain services: `ConflictResolutionPolicy` (`FileChange` × `FileChange` →
  `ConflictResolution`, table in §5), `SyncRetryPolicy`.
- Ports: `VersionControl` (with its types `MergeOutcome` — `UpToDate`,
  `FastForwarded`, `Diverged` —, `Conflict`, `ResolvedConflict`, `PushOutcome`,
  `RepositoryStatus`, `Revision`, `VersionControlError`), `CredentialStore`
  (`Credentials::Anonymous | Token`), `Clock`, `DeviceInfo`.
  The merge is two-phase: the adapter reports conflicts (`merge_remote`), the use case
  decides with the policy, the adapter applies the decisions (`conclude_merge`).
- Use cases: `InitRepository`, `CloneRepository`, `ConnectRemote`, `SynchronizeVault`
  (returns a `SyncReport`), `GetRepositoryStatus`, `ListNoteHistory`,
  `ReadNoteRevision`, `StoreAccessToken` (an empty token deletes it),
  `CheckAccessToken`, `ListBranches` (local and remote branches, refreshed from the
  remote when it is reachable), `SwitchBranch` (commits pending edits on the current
  branch, then checks out the other one, tracking the remote branch when it is new
  locally). The branch is chosen per device and is not stored in the vault.

**`preferences`**
- Value objects: `Locale` (`en`, `es`, `zh-CN`, `ca` only), `Theme` (`system`, `light`,
  `dark`), `AutoSyncMinutes` (0 disables, max a day, default 5), `RecentVaults`
  (absolute paths, deduplicated, most recent first, max 8), `RecentCommands` (command ids
  run from the palette, most recent first, max 10).
- Aggregate: `Preferences` (no locale means "follow the system").
- Port: `PreferencesRepository`; adapter `JsonFilePreferencesRepository` (atomic writes).
- Use cases: `GetPreferences`, `UpdatePreferences`, `RememberVault`, `ForgetVault`, `RememberCommand`.

### 4.7 Command contract and errors

Tauri commands are named `<context>_<action>` in snake_case:
- `app_capabilities` (`CapabilitiesView`: can the platform open any folder, print and open more
  windows, where managed vaults live);
- `notes_get_properties_display`, `notes_set_properties_display` (`visible`, `hidden` or `source`);
- `notes_get_editor_settings`, `notes_set_editor_setting` (`spellcheck`, `vimMode` or `livePreview`, on
  or off);
- `notes_get_files_and_links`, `notes_set_files_and_links` (`FilesAndLinksView`);
- `notes_get_appearance`, `notes_set_appearance` (`AppearanceView`; its `snippets` are ignored when
  saving), `notes_read_snippet` (a snippet's CSS by name);
- `notes_get_hotkeys`, `notes_set_hotkeys` (`null` hotkeys restore the command's default);
- `notes_get_pinned_commands`, `notes_set_pinned_commands` (Obsidian command ids);
- `notes_open_vault`, `notes_create_vault`, `notes_delete_vault` (mobile only: deletes a
  vault kept in the app storage, closes it if open and forgets it), `notes_list_entries`, `notes_read_note`, `notes_save_note`,
  `notes_create_note`, `notes_create_base`, `notes_create_canvas`, `notes_read_canvas`,
  `notes_save_canvas` (`CanvasView`: flat nodes with `kind` `text`, `file`, `link` or `group`), `notes_create_folder`, `notes_rename_entry`, `notes_merge_note`,
  `notes_delete_entry`, `notes_search`, `notes_find_backlinks`, `notes_find_unlinked_mentions`, `notes_find_outgoing_mentions` (offsets in UTF-16 units of
  the given text), `notes_link_mention`,
  `notes_resolve_links` (with `from`, the note the links are in, as `notes_resolve_files`),
  `notes_list_outgoing_links` (`from` and the note's text),
  `notes_write_link` (the text of a new link or embed from `from` to `target`),
  `notes_follow_link`, `notes_query_base` (`BaseTableView`), `notes_query_embedded_base` (a
  `.base` file or a code block shown in a note), `notes_add_note_to_base` (returns the new note's path), `notes_edit_base_view` (configure, add,
  duplicate or delete a view; returns the index to show), `notes_set_note_property`, `notes_rename_property`, `notes_list_tags`, `notes_list_templates`, `notes_create_unique_note`, `notes_insert_template` (cursor in UTF-16
  units), `notes_list_workspaces`, `notes_save_workspace`, `notes_load_workspace`,
  `notes_delete_workspace` (`WorkspaceLayoutView`: panes, `row` or `column`, active pane),
  `notes_list_bookmarks`, `notes_add_bookmark`, `notes_remove_bookmark`,
  `notes_move_bookmark`, `notes_list_snapshots`, `notes_read_snapshot` (`takenAt` in local
  wall-clock milliseconds read as UTC), `notes_read_properties`
  (`bodyStart` in UTF-16 units, as JavaScript slices strings), `notes_write_properties`,
  `notes_list_properties`, `notes_resolve_files`, `notes_save_attachment` (raw bytes in the
  body, note and file name percent-encoded in the `x-note` and `x-file-name` headers);
- `sync_synchronize`, `sync_get_status`, `sync_init_repository`, `sync_connect_remote`,
  `sync_clone_repository`, `sync_list_note_history`, `sync_read_note_revision`,
  `sync_store_access_token`, `sync_has_access_token`, `sync_list_branches`,
  `sync_switch_branch`;
- `preferences_get`, `preferences_update`, `preferences_forget_vault`,
  `preferences_remember_command`;
- `editor_flush_completed`.

Paths crossing the boundary are vault-relative, `/`-separated, NFC strings (the vault
itself is an absolute path). Events (core → frontend): `notes://changed { paths }`,
`sync://started`, `sync://finished` (`SyncReportView`), `sync://failed` (`ErrorView`),
`editor://flush-requested` (`FlushRequestView`).

Errors reach the frontend as `ErrorView { code, params }`. **The core never returns
user-facing text**; the frontend maps `code` to the i18n key `errors.<code>` and may use
`params` (`path`, `url`, `value`, `detail`). Codes: `vault_not_open`, `vault_not_found`,
`invalid_path`, `already_exists`, `not_found`, `invalid_move`, `empty_query`,
`invalid_url`, `invalid_token`, `invalid_preference`, `not_a_repository`,
`already_a_repository`, `auth_required`, `auth_failed`, `network`, `file_too_large`,
`push_rejected`, `credentials_unavailable`, `invalid_base`, `invalid_property`, `invalid_date`, `invalid_bookmarks`, `invalid_settings`, `invalid_canvas`, `io`,
`unexpected`.

### 4.8 Frontend conventions

- Gateways call the core only through `shared/gateway/call.ts`, which always rejects
  with an `ErrorView`. Types come from `shared/bindings/` (generated, never edited).
- State lives in one Zustand store per context (`useVault`, `usePreferences`). Store
  actions throw `ErrorView`s; UI handlers wrap them with `reportingErrors`, which shows
  a translated notification (`shared/ui/notificationStore.ts`).
- Components select plain values from stores; never return new arrays or objects from
  a selector (it re-renders forever).
- `workspace/` is the only place that combines several contexts in the UI, like
  `src-tauri` does in the core.
- File names differ by more than letter case (macOS file systems ignore case).
- Mobile screens: Android draws edge to edge; `MainActivity` pads the content by the
  system bars, cutout and keyboard insets, and CSS also honours `env(safe-area-inset-*)`
  (`viewport-fit=cover`). Every mobile UI change is checked on a device or emulator
  screenshot (`adb exec-out screencap -p`), not only in tests.
- Android Wi-Fi: while visible, `MainActivity` holds a low-latency `WifiLock`. Without it,
  Wi-Fi power saving on some routers held GitHub's HTTPS replies back for 10–60 s, so
  every sync stalled (measured on a Pixel 8 on 2026-11-25; the same requests from the
  Mac on the same network took 0.2 s). Commits are named after the device model
  (`ro.product.model`) because Android's hostname is always `localhost`.
- Sidebar: the file tree (indent guides per open folder) or, with `⌕` / `Mod+Shift+F`, the
  search panel: files by fuzzy name (`fuzzyMatch`: letters in order, word starts and
  consecutive letters score higher, at most one jump into the middle of a word; folders
  are matched only when the query has a `/`) and note text grouped by file. `Mod+O`
  uses the same file matching.
- Icons are inline SVGs in `shared/ui/Icon.tsx`, not emoji. The window has
  `dragDropEnabled: false` so files dropped from the system reach the editor's HTML drop
  events instead of Tauri's native handler.
- Images in the editor show below their line; dragging the corner of a vault image's frame
  (`.cm-image-handle`) sets its width in the embed (`![[image.png|300]]`, `resizedEmbed`).
- Editor context menu (mouse only; touch keeps the system's selection menu): cut, copy,
  paste (images in the clipboard become attachments), insert image or template, and on
  an embedded image open, show in file tree (`useTreeReveal` opens its folders), copy link,
  rename and delete.
- Hotkeys: every shortcut outside the editor goes through `AppShell`'s keydown handler, which
  turns the event into an Obsidian hotkey (`hotkeyOf`: `Mod` is ⌘ on macOS and Ctrl elsewhere,
  letters and digits by physical key) and runs the command bound to it (`commandFor`: the vault's
  `hotkeys.json` entry if any, else the command's default `hotkey`; events the editor already
  handled are skipped). `HotkeysDialog` (Settings → Hotkeys, `jade:open-hotkeys`) records, removes
  and restores hotkeys per command and marks the ones two commands share.
- Tabs and split panes: `useVault.panes` holds the panes side by side (`direction`: `row` or
  `column` for all of them), each with its own tabs and selected file; `selected` and `tabs`
  are the active pane's. `Panes` shows every pane with its `TabBar`; pressing or focusing a pane
  makes it active, so tree, palette and side panels act on it (on phones only the active pane
  shows). A click on a note opens it in the current tab; `Mod`+click (tree, search, preview links),
  `Mod+Shift`+click (editor links) or the middle button opens a new tab, and `Mod+Alt`+click a
  new pane to the right (`linkTargetOf`). Tabs are dragged to reorder them or onto another pane's
  tab bar to move them there (`moveTabToPane`), and have a menu (close, close others, close all,
  split right or down, stack or unstack; also `workspace:split-vertical` and
  `workspace:split-horizontal`); closing a pane's last tab closes the pane. A stacked pane shows
  all its tabs side by side, each with its title and its own editor. The layout is
  remembered per vault in `localStorage` (`jade:tabs:<vault>`) without the missing files.
- Canvas (`.canvas` files, `CanvasBoard`; `canvas:new-file` and the tree's New canvas): text cards
  rendered as Markdown and edited with a double click, notes (`EmbeddedNote`) and images, web pages,
  groups and edges drawn as SVG curves with arrows and labels. Drag the background or scroll to
  pan, `Mod`+wheel or the toolbar to zoom, drag cards to move them (a group takes the cards inside
  it, `movingWith`), the corner to resize and a side handle onto another card to connect them;
  double-click the background to add a card, `Delete` removes the selection and its edges, and
  the toolbar adds cards, files, web pages and groups and colours the selection (Obsidian's six
  colours or `#hex`). The pure edits live in `canvasEdits.ts`; changes are saved 500 ms after
  the last one and when the canvas closes.
- Pop-out windows (desktop only, `canOpenWindows`): the tab menu's "Move to new window" and
  `workspace:move-to-new-window` open the file in a `popout-*` window (`windowGateway`, capability
  `core:webview:allow-create-webview-window`) that loads `index.html?vault=…&file=…`; `main.tsx`
  renders `PopoutWorkspace` there: only the panes, following file changes and flush requests,
  without remembering its tabs (`stopRememberingLayout`). Every window shares the core's open
  vault and lock.
- Workspaces (`workspaces:save-and-load`, `WorkspacesDialog`): save the open panes and tabs
  under a name (`savedLayout`), load one (`restoreLayout`, missing files left out) or delete it.
- One editor per pane, or per tab in a stacked pane (`editorFor(editorKey(pane, tab))`): `useEditor`
  reads the editor it is rendered under (`EditorContext`), or the active one outside panes and in
  `getState()`; editors no pane shows are saved and dropped (`keepEditors`). A note
  open in two panes shares its draft and is saved once; `flushEditors` (before syncs, renames,
  merges and branch switches) and `reloadEditors` cover every pane.
- Command palette (`Mod+P` or the sidebar button): every command in `workspace/commands.ts`
  with Obsidian's command ids where Obsidian has one (`jade:` otherwise). With no query it
  lists pinned commands, then recent ones, then the rest by name; a query ranks them with
  `fuzzyMatch`. Editor commands reach the open note through `useEditorCommands`.
  `random-note` opens another note of the vault at random (`openRandomNote`).
- Find and replace in a note is CodeMirror's search panel (`Mod+F`, `Mod+Alt+F` for
  replace), translated through `EditorState.phrases` (`editor.search.*`) and styled in
  `editorTheme`.
- Task lists: `TaskMarker` nodes of the Markdown tree become clickable checkboxes in the
  editor (done tasks are struck through), `Mod+L` toggles the selected lines
  (`toggleTask`), and preview checkboxes carry their source line (`data-line`) so a click
  flips that line (`flipTask`). Enter continues lists (`insertNewlineContinueMarkup`).
- Tags (`#name`, not in code, headings or numbers) are highlighted in the editor and
  suggested after `#` from `notes_list_tags`. `Mod`+click in the editor or a click in the
  preview searches the tag (`useSearch.show("#tag")`).
- Slash commands: `/` at the start of a word in the editor (outside code) suggests every
  palette command; `AppShell` registers them, translated, in `useSlashCommands`.
- Note composer: `note-composer:merge-file` picks a note to merge the open one into
  (`useVault.merge`); `note-composer:split-file` asks for a title and moves the selection to
  a new note, leaving a link to it (`notes_write_link`) in its place.
- Link autocomplete: after `[[` the editor suggests notes, after `![[` every file; picking one
  replaces what was typed with the link `notes_write_link` returns (`completeNote`), so it
  follows the vault's link format and may become a Markdown link.
- Heading and block links: after `[[Note#` the editor suggests the note's headings, after
  `[[Note#^` its blocks (`blocksOf`: paragraphs and list items); picking one without an id
  appends a new ` ^abc123` to it (`withBlockId`, saved to the linked note or edited in place
  for the open note) (`completeSubpath`); following `Note#Heading` or `Note#^id`
  (also `#Heading` in the same note) opens the note and reveals the line
  (`useReveal.revealIn`, settled by `NoteView` once the note is loaded).
- Embedded notes: `![[Note]]`, `![[Note#Heading]]` and `![[Note#^block]]` leave an
  `.embedded-note` placeholder (with the link card as fallback) that `Preview` fills with
  `EmbeddedNote` (`embeddedPart` cuts the section or block), up to three levels deep.
- Media embeds: `![[file.mp3]]` and the other audio formats play in `<audio controls>`,
  videos in `<video controls>` and `![[file.pdf]]` (`#page=N` honoured) in an `<iframe>`;
  `mediaKind` picks the element and `useImages` resolves the asset URL (CSP allows
  `media-src`/`frame-src` for `asset:`). Canvas embeds stay as link cards.
- Audio recorder: the microphone button in edit mode and the `audio-recorder:start` command
  toggle `useRecorder` (`MediaRecorder`); the recording (`Recording YYYYMMDDHHmmss.webm|m4a`)
  goes through `useAttachmentQueue`, which the editor drains at the cursor as an attachment
  embed. Needs `RECORD_AUDIO` on Android and `NSMicrophoneUsageDescription` (`src-tauri/Info.plist`) on macOS.
- Math, diagrams and footnotes in the preview: `$…$` inline and `$$…$$` blocks (`mathRules.ts`, no
  space inside the dollars and no digit after the closing one, so prices stay text) render with
  KaTeX; ` ```mermaid ` blocks leave a `[data-mermaid]` placeholder that `drawDiagrams` fills with
  Mermaid's SVG (`securityLevel: "strict"`, dark theme with the app; invalid diagrams show their
  source); footnote references scroll to their definition.
- Right-to-left text: each editor line (`perLineTextDirection`, `unicode-bidi: plaintext`)
  and each preview block takes the direction of its own text.
- `jade://` links, like Obsidian's URIs: `jade://open?vault=<folder name>&file=<note>` (or
  `path=<absolute vault path>`) and `jade://search?vault=…&query=…`. `deepLinkGateway` hands the
  links the system opens to `followJadeLink`, which finds the vault (`findVault`: the open one,
  then recent ones by folder name), opens it, then the note (`notes_resolve_files`) or the search.
- Files and links (Settings → Files and links, `FilesAndLinksDialog`, `useFilesAndLinks`): the
  vault's new-note location, link format, wikilinks or Markdown links, attachment folder,
  excluded files (one filter per line) and where deleted files go.
- Appearance (Settings → Appearance, `AppearanceDialog`, `useAppearance`): `applyAppearance` sets
  `--font-text-size` (note text in the editor and preview, 16 px by default as in Obsidian),
  `--font-text`, `--font-monospace`, `--font-interface` and the accent variables on the root, and
  puts the enabled snippets' CSS in a `<style id="jade-css-snippets">`; closing the vault undoes it.
- Spellcheck, Vim keys and live preview follow the vault's `.obsidian/app.json` (`useEditorSettings`,
  Settings dialog): the editor reconfigures a compartment for the `spellcheck` attribute, another,
  first in the extension list, for `vim()`, and another for `livePreview`, which hides headings'
  `#`, emphasis, strikethrough and inline code marks and the syntax of links (wikilinks and
  Markdown links show only their text) except on the lines a selection touches and in code
  (`hiddenSyntax`). `editor:toggle-source` switches it with source mode.
- Slides (`slides:start`): `SlidesView` presents the open note full screen, one `---`-separated
  part at a time (`slidesOf`, ignoring `---` inside code), with arrows/space/PageUp/PageDown and
  `Escape` to leave.
- Graph: `BuildGraph` (`GraphBuilder` over the notes that are not excluded: sorted by path, then unresolved targets; links
  deduplicated, without self links or attachments) behind `notes_graph`; `graph:open` shows the
  whole vault (`GraphDialog`) and the side panel's local graph keeps the notes within 1–3 links
  of the open one (`localGraph`). `GraphCanvas` draws an SVG with a deterministic force layout
  (`layoutGraph`), wheel zoom, drag to pan and hover highlighting; clicking a note opens it.
- Tables (`tables.ts`): `Tab`/`Shift-Tab` inside a table reformat it (`parseTable`,
  `formatTable`: padded cells, alignment row) and move between cells, adding a row after the
  last one; palette commands insert a table, add/delete rows and columns and align the column
  under the cursor (Obsidian's `editor:insert-table`, `editor:table-*` ids).
- Conflict copies: a note named like a `ConflictCopyName` whose original exists shows a banner;
  `ConflictMergeDialog` diffs both (`diffLines`, line LCS), lets each change keep this note, the
  copy or both (`mergeHunks`), saves the original and deletes the copy.
- File recovery (`file-recovery:open`): `FileRecoveryDialog` lists the notes with snapshots
  (deleted ones marked), their snapshots and the chosen one's text; restoring writes it back
  (through the editor when the note is open) and opens the note.
- Export to PDF (`workspace:export-pdf`, desktop only: `canPrint`): `ExportPdfDialog` picks page
  size, orientation, margins and title, renders the note into a `[data-print-root]` portal
  shown only under `@media print` with a `pageStyle` `@page` rule, and `app_print` opens the
  webview's print dialog (save as PDF there). Android's webview cannot print.
- Page preview: hovering a wikilink with `Mod` (editor or preview) shows the linked note
  in a popover (`HoverPreview`, `useHoverPreview`); it closes shortly after the pointer
  leaves the link and the popover, or with `Escape`.
- Footnotes panel: `[^label]:` definitions and inline `^[…]` footnotes of the open note
  (`footnotesOf`); a click reveals the line.
- Outline: headings can be dragged onto another one to move their whole section
  before it or after its section (`moveSection`).
- Folding: chevrons in the editor gutter fold headings and lists (`foldKeymap`, palette
  commands `editor:toggle-fold`, `editor:fold-all`, `editor:unfold-all`). Folded lines
  are remembered per note in `localStorage` (`jade:folds:<vault>:<path>`).
- Base tables are a `grid`: click or arrows select a cell, `Home`/`End` jump in the row,
  `Enter`/`F2`/typing edit it, `Delete` clears it, copy/cut/paste work on the selected
  cell, and `Mod+Z` / `Mod+Shift+Z` / `Ctrl+Y` undo and redo the view's property edits
  (`useEditHistory`). WebKit only enables Copy/Paste in the menu when `beforecopy`/
  `beforepaste` are cancelled, so the grid cancels them while a cell is selected.
- Tests use `mockIPC(..., { shouldMockEvents: true })`, record the commands invoked and
  assert on them; they unmount and flush pending promises before `clearMocks`.

## 5. Sync algorithm (`SynchronizeVault`)

Only one sync runs at a time. Note writes and sync share a lock so files are never
written during checkout or merge.

1. The core asks the editors to save pending edits: it emits `editor://flush-requested
   { id }` to every window, each one saves and calls `editor_flush_completed(id)`, and the core
   waits for one answer per window, at most 2 s in all (`FlushCoordinator`), before continuing.
2. Stage everything (respecting `.gitignore`, including deletions). If the tree differs
   from `HEAD`, commit with message `Sync from <device-name>`.
3. Fetch `refs/heads/<branch>` from `origin` into `refs/remotes/origin/<branch>`.
4. Merge: up to date → nothing; fast-forward (or unborn local branch) → move the ref and
   check out; divergent → merge, resolve every conflict with `ConflictResolutionPolicy`,
   and create a merge commit (`Merge remote changes`) with both parents.
5. Push `<branch>`. If rejected because the remote moved, repeat from step 3 (at most 3
   attempts, `SyncRetryPolicy`), then fail with `push_rejected`.
6. Report every path changed by the merge (`notes://changed`).

Error handling by type: authentication and validation errors fail immediately and are
not retried; network errors fail the current sync and the scheduler tries again at the
next interval.

Hard rules: **never** force-push, rewrite history, reset or discard user content. With no
remote, sync is a local commit only. SSH remote URLs are used over HTTPS for network
operations; the stored remote is left untouched.

**Conflict resolution policy** — no `<<<<<<<` markers are ever written into notes:

| Local | Remote | Result |
|---|---|---|
| modified | modified | local stays at the path; remote saved as a `ConflictCopyName` |
| modified | deleted | keep local |
| deleted | modified | keep remote |
| deleted | deleted | delete |

Text written into the repository (commit messages, conflict suffix) is **always English
and fixed**, regardless of UI language.

**Open note changed on disk** (by a sync or by another app): if the editor has no
unsaved edits it reloads the note. If it has unsaved edits, it keeps them and they are
saved over the file. Decision of 2026-11-22 (option B): the flush before every sync
makes this rare; the accepted risk is that a change made by another app to the open
note while it has unsaved edits can be overwritten in the working tree (it stays in
the Git history if it had been committed).

Auto-sync every N minutes (default 5, `0` disables), plus a manual button and `Mod+S`.
Auto-save to disk 600 ms after the last keystroke.

## 6. Vault and Git details

- Hidden entries (name starting with `.`) are not listed. `.obsidian/` is only modified in
  `types.json`, `bookmarks.json`, `workspaces.json`, `appearance.json`, `hotkeys.json`, `app.json` (`propertiesInDocument`,
  `spellcheck`, `vimMode`, `livePreview`, `newFileLocation`, `newFileFolderPath`, `newLinkFormat`,
  `useMarkdownLinks`, `attachmentFolderPath`, `userIgnoreFilters`, `trashOption`) and `command-palette.json` (`pinned` only), in the format Obsidian
  writes. Approved on 2026-12-07 but not used yet: the remaining keys of `app.json`;
  `.jade/` is reserved for future per-vault data.
- Repositories opened or created by Jade get `core.precomposeunicode=true` and
  `core.autocrlf=false`. File contents are never rewritten.
- Files larger than 100 MB block the commit with `file_too_large` (GitHub limit).
- Commit author: the repository/global Git identity; fallback `Jade <jade@localhost>`.
- Authentication: HTTPS with a token (username `x-access-token`) pasted in Settings;
  sign-in through a GitHub App with device flow comes in phase 8.
  Credential callbacks give up after 2 attempts to avoid libgit2 retry loops.
- Wikilink syntax supported: `[[Target]]`, `[[Target|Alias]]`, `[[Target#Heading]]`,
  `![[Embed]]`; Markdown links `[text](path.md#Heading)` and `![alt](file.png)`, also relative
  (`./`, `../`). Following a missing link creates the note where new notes go (Files and links).

## 7. Testing

TDD is mandatory (§2). Two kinds of tests, both required:

| Suite | Scope | Location |
|---|---|---|
| Unit | Domain and application in isolation; ports replaced by `mockall` mocks | `crates/<ctx>/tests/unit/<layer>/…` mirroring `src/`, crate root `tests/unit/main.rs` |
| Functional | Complete flows written in Gherkin, run with `cucumber` against real adapters on temporary directories | `crates/<ctx>/tests/features/*.feature`, runner `tests/functional/main.rs` (`harness = false`); `src-tauri/tests/features/` for cross-context flows |
| Frontend | Components and stores with Vitest + RTL; the core is replaced with `mockIPC` | next to the code, `*.test.tsx` |

Functional tests never touch the network: remotes are bare repositories on disk
(`file://`), and the credential store is an in-memory adapter. Sync between devices is
tested with two clones of the same bare remote.

Required coverage:
- every value object invariant, every `ConflictResolutionPolicy` row, every use case
  (success and each error) → unit tests;
- every use case → at least one Gherkin scenario;
- locale completeness: a test fails if any locale misses a key present in `en` or has
  extra keys;
- the architecture test (§4.2).

Test files under `tests/` may start with `#![allow(clippy::expect_used)]`; production
code may not use `unwrap`/`expect` (enforced by workspace lints).

Coverage thresholds, enforced in CI: domain + application **≥ 95 %** lines; Rust overall
**≥ 85 %**; frontend **≥ 80 %**. Excluded from the Rust figure because they only run
inside the Tauri runtime and contain no logic: `src-tauri/src/{commands/, lib.rs,
main.rs, scheduler.rs, watcher.rs}` (their pure helpers are still unit tested). The
`KeyringCredentialStore` and `OsTrash` adapters are counted but not exercised (no keychain in CI;
tests never send files to the real trash).

### Unit test conventions

1. **Arrange / Act / Assert** — every test has the three comments `// Arrange`,
   `// Act`, `// Assert` as phase separators (the only comments allowed in the codebase).
2. **Mock setup in meaningful helpers** — any mock configuration goes in a function
   starting with `given_` (stubs/state) or `expect_` (expectations). The name gives
   meaning to the test, not the mechanics:
   ```rust
   fn given_the_remote_has_new_commits(vc: &mut MockVersionControl) { … }
   fn expect_a_merge_commit_is_created(vc: &mut MockVersionControl) { … }
   ```
3. **Order inside a test file**: shared setup, `#[test]` functions, `given_*`/`expect_*`
   helpers, test data builders.
4. **Object Mothers** — factories for domain objects live in
   `crates/<ctx>/tests/support/mothers/` (e.g. `NoteMother::with_content("…")`), with
   valid defaults and overrides only for what each test cares about.
5. Test names describe behaviour: `rejects_paths_that_escape_the_vault`.

### Functional test conventions

- One `.feature` per use case or flow, named after it (`synchronize_vault.feature`).
- Steps grouped by topic in `tests/functional/steps/` (`device_steps.rs`, `remote_steps.rs`); the cucumber `World` in `tests/functional/world.rs`; port doubles that need no mocking (fixed clock, named device) in `tests/functional/doubles.rs`.
- Fictitious data only: no real people, companies or URLs. Remotes use
  `https://git.example.com/…` in parsing tests.

## 8. Internationalisation

- Locales: `en` (reference and fallback), `es`, `zh-CN`, `ca`.
- Every user-visible string goes through i18next; no hard-coded UI text.
- Keys are namespaced by context (`notes.tree.newNote`, `errors.auth_failed`).
- Language: detected from the OS, overridable in preferences. Native menus are built in
  `src-tauri` from the selected locale.
- Dates and numbers via `Intl` with the active locale. CJK uses system fonts.

## 9. Security and privacy

- Strict CSP; no remote scripts, styles or fonts.
- markdown-it with `html: false`. External links open in the system browser via
  `tauri-plugin-opener`; the WebView never navigates away.
- Tauri capabilities: the minimum needed, listed explicitly.
- The token lives only in the OS credential store; never logged, never written to
  preferences, never returned to the frontend.
- Logs (`tracing`) never include note contents or tokens; note paths only at `debug`.
- No secrets in the repository; CI signing material lives in GitHub Secrets.

## 10. Tooling and CI

`Makefile` targets: `make dev`, `make test` (all suites), `make coverage`, `make lint`,
`make check` (format + lint + tests + coverage thresholds, what CI runs).

- `main` is always releasable. Work in `feat/…`, `fix/…`, `chore/…` branches, merged via
  PR with squash.
- Semver; the version is kept in sync in `package.json`, the workspace `Cargo.toml` and
  `tauri.conf.json`.
- CI (GitHub Actions): on PR → `make check` on ubuntu, macOS and Windows, and `cargo check` of the
  shell for Android (arm64) so mobile-only compile errors do not wait for a release. `release.yml`: on tag `v*` → `tauri-action` builds macOS (universal `.dmg`),
  Linux (`.deb`, `.rpm`, AppImage, built on Ubuntu 22.04 for older glibc) and Windows (`.msi`,
  NSIS `.exe`) and publishes the release; then a debug arm64 Android APK is attached to
  it. Run manually (`workflow_dispatch`) → the same installers as downloadable
  artifacts for testing. Installers are not signed yet; the README explains how to open
  them. iOS is built locally until signing is set up.

## 11. Roadmap

Each phase ends with `make check` green and a manual smoke test by the maintainer.

**Phase 0 — Foundations.** Workspace, the three context crates with architecture tests,
`shared::UseCase`, Tauri + React scaffold, i18n with the four locales, CI, coverage,
LICENSE. `sync` domain and `Git2VersionControl` with full unit and Gherkin coverage
(commit, fetch, fast-forward, merge, every conflict case, push retry, two-device flows).

**Phase 1 — MVP on macOS.** Welcome screen (open folder, clone from GitHub, recent
vaults); file tree with context menu; CodeMirror editor with styled Markdown, auto-save,
wikilink autocomplete and Mod+click navigation; preview toggle; quick switcher
(`Mod+O`); full-text search (`Mod+Shift+F`); backlinks; per-note history with view and
restore; sync with status indicator; preferences (language, token, auto-sync, remote,
init repository); external change watcher; light/dark theme.

**Phase 2 — Ubuntu.** Linux installers in CI, platform fixes found on a real Ubuntu,
renaming a note updates links to it.

**Phase 3 — Android.** Vaults in app storage (clone-based), Android credential store,
mobile layout.

**Phase 4 — Properties and Bases.** Frontmatter properties shown as fields when reading
and edited as a form (text, list, number, checkbox, date, date and time, tags, aliases),
value suggestions from the vault, property types in `.obsidian/types.json`, properties
view; `.base` files with every view type (table, cards, list, kanban), the full
expression language (filters, formulas, functions, summaries, group by), editing from the
view, embedded bases.

**Phase 5 — Editor.** Obsidian-style live preview, callouts, embedded notes, images, PDF,
audio and video via the asset protocol, math, Mermaid diagrams, footnotes, highlights,
comments, tables, task lists, folding, block references, page preview on hover,
attachments by paste or drop, visual conflict merge view.

**Phase 6 — Knowledge views.** Graph view (global and local), canvas (`.canvas`, JSON
Canvas), tags view, outline, outgoing links and unlinked mentions, bookmarks, search
operators, footnotes view.

**Phase 7 — Workflow.** Tabs and split panes, command palette, configurable hotkeys,
slash commands, templates, daily notes, unique note creator, note composer, random note,
word count, file recovery snapshots, workspaces, slides, audio recorder, export to PDF,
settings parity (files and links, appearance, CSS snippets), `jade://` links, web viewer.

Phases 4–7 aim at parity with Obsidian's built-in features (decision of 2026-11-23).
Community plugins, Obsidian Publish and Obsidian Sync are out of scope.

**Phase 8 — Sign in with GitHub.** GitHub App with device flow (decision of
2026-11-22, option C): the user picks which repositories Jade may access, tokens expire
and are refreshed automatically. Until then a pasted token (ideally fine-grained and
limited to the vault repository) is the only authentication.

**Phase 9 — Windows.** Windows build in CI and platform fixes.

**Phase 10 — iOS.** As phase 3, plus Files app integration.

## 12. Development environment

Requirements: Node ≥ 20, Rust stable (rustup) with `cargo-llvm-cov`, Xcode (macOS/iOS),
Android Studio + NDK (Android), and on Linux the Tauri system packages (webkit2gtk,
libsecret/dbus).

```
npm install
make dev          # run the desktop app
make check        # everything CI runs
make android-dev  # run on a connected Android device or emulator
make android-apk  # debug APK for arm64 phones
```

Android needs the SDK, the NDK (Android Studio → SDK Tools → NDK) and the Rust
targets `aarch64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android` and
`x86_64-linux-android`. The `Makefile` points `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME`
at the default Android Studio locations on macOS; override them if yours differ. The
generated Android project lives in `src-tauri/gen/android` and is committed.

App icons are generated from the SVG sources in `src-tauri/icons/source/` with
`npx tauri icon src-tauri/icons/source/icons.json` (desktop, Android adaptive icon and
iOS); `public/jade.svg` is the same gem for the welcome screen and favicon.
