import {
  useEditorCommands,
  type EditorCommand,
} from "../notes/store/editorCommandStore";
import { useEditorSettings } from "../notes/store/editorSettingsStore";
import { useVault } from "../notes/store/vaultStore";
import { createUniqueNote, openDailyNote } from "../notes/ui/datedNote";
import { openRandomNote } from "../notes/ui/randomNote";
import { reportingErrors } from "../shared/ui/notificationStore";
import { useSync } from "../sync/store/syncStore";
import { moveToNewWindow } from "./popout";

export type Command = {
  id: string;
  label: string;
  hotkey?: string;
  run: () => void;
};

export type ShellActions = {
  openSwitcher: () => void;
  openPalette: () => void;
  openHotkeys: () => void;
  openSearch: () => void;
  openSettings: () => void;
  chooseBranch: () => void;
  mergeNote: () => void;
  openGraph: () => void;
  openFileRecovery: () => void;
  openWorkspaces: () => void;
  create: (kind: "newNote" | "newFolder" | "newBase" | "newCanvas") => void;
};

const TABLE_COMMANDS: [string, string, EditorCommand][] = [
  ["editor:insert-table", "editor.table.insert", "insertTable"],
  ["editor:table-row-after", "editor.table.addRow", "tableAddRow"],
  ["editor:table-col-after", "editor.table.addColumn", "tableAddColumn"],
  ["editor:table-row-delete", "editor.table.deleteRow", "tableDeleteRow"],
  ["editor:table-col-delete", "editor.table.deleteColumn", "tableDeleteColumn"],
  ["editor:table-col-align-left", "editor.table.alignLeft", "tableAlignLeft"],
  [
    "editor:table-col-align-center",
    "editor.table.alignCenter",
    "tableAlignCenter",
  ],
  [
    "editor:table-col-align-right",
    "editor.table.alignRight",
    "tableAlignRight",
  ],
];

export function shellCommands(
  actions: ShellActions,
  noteOpen: boolean,
  canPrint = false,
  canOpenWindows = false,
): Command[] {
  const commands: Command[] = [
    {
      id: "switcher:open",
      label: "commands.openSwitcher",
      hotkey: "Mod+O",
      run: actions.openSwitcher,
    },
    {
      id: "command-palette:open",
      label: "commands.openPalette",
      hotkey: "Mod+P",
      run: actions.openPalette,
    },
    {
      id: "global-search:open",
      label: "commands.search",
      hotkey: "Mod+Shift+F",
      run: actions.openSearch,
    },
    {
      id: "file-explorer:new-file",
      label: "tree.newNote",
      run: () => actions.create("newNote"),
    },
    {
      id: "file-explorer:new-folder",
      label: "tree.newFolder",
      run: () => actions.create("newFolder"),
    },
    {
      id: "bases:new-file",
      label: "tree.newBase",
      run: () => actions.create("newBase"),
    },
    {
      id: "canvas:new-file",
      label: "tree.newCanvas",
      run: () => actions.create("newCanvas"),
    },
    {
      id: "daily-notes",
      label: "daily.open",
      run: () => void openDailyNote(),
    },
    {
      id: "zk-prefixer",
      label: "commands.uniqueNote",
      run: () => void createUniqueNote(),
    },
    {
      id: "random-note",
      label: "commands.randomNote",
      run: () => openRandomNote(),
    },
    {
      id: "workspace:close",
      label: "commands.closeTab",
      hotkey: "Mod+W",
      run: () => {
        const active = useVault.getState().selected;
        if (active !== null) {
          useVault.getState().closeTab(active);
        }
      },
    },
    {
      id: "workspace:split-vertical",
      label: "commands.splitRight",
      run: () => useVault.getState().split("row"),
    },
    {
      id: "workspace:split-horizontal",
      label: "commands.splitDown",
      run: () => useVault.getState().split("column"),
    },
    {
      id: "workspace:next-tab",
      label: "commands.nextTab",
      hotkey: "Ctrl+Tab",
      run: () => useVault.getState().cycleTab(1),
    },
    {
      id: "workspace:previous-tab",
      label: "commands.previousTab",
      hotkey: "Ctrl+Shift+Tab",
      run: () => useVault.getState().cycleTab(-1),
    },
    {
      id: "jade:sync",
      label: "commands.sync",
      hotkey: "Mod+S",
      run: () => void reportingErrors(() => useSync.getState().synchronize()),
    },
    {
      id: "jade:choose-branch",
      label: "commands.chooseBranch",
      run: actions.chooseBranch,
    },
    {
      id: "graph:open",
      label: "graph.open",
      run: actions.openGraph,
    },
    {
      id: "workspaces:save-and-load",
      label: "commands.manageWorkspaces",
      run: actions.openWorkspaces,
    },
    {
      id: "file-recovery:open",
      label: "recovery.open",
      run: actions.openFileRecovery,
    },
    {
      id: "app:open-settings",
      label: "settings.title",
      run: actions.openSettings,
    },
    {
      id: "jade:open-hotkeys",
      label: "hotkeys.title",
      run: actions.openHotkeys,
    },
    {
      id: "app:open-vault",
      label: "layout.closeVault",
      run: () => useVault.getState().close(),
    },
  ];
  if (noteOpen) {
    commands.push(
      {
        id: "editor:open-search",
        label: "editor.search.findInNote",
        hotkey: "Mod+F",
        run: () => useEditorCommands.getState().request("search"),
      },
      {
        id: "editor:open-search-replace",
        label: "editor.search.findAndReplace",
        hotkey: "Mod+Alt+F",
        run: () => useEditorCommands.getState().request("replace"),
      },
      {
        id: "editor:toggle-checklist-status",
        label: "editor.toggleTask",
        hotkey: "Mod+L",
        run: () => useEditorCommands.getState().request("task"),
      },
      ...TABLE_COMMANDS.map(([id, label, command]) => ({
        id,
        label,
        run: () => useEditorCommands.getState().request(command),
      })),
      {
        id: "editor:toggle-source",
        label: "commands.toggleSource",
        run: () => {
          const { livePreview, change } = useEditorSettings.getState();
          void reportingErrors(() => change("livePreview", !livePreview));
        },
      },
      {
        id: "editor:toggle-fold",
        label: "editor.folding.toggle",
        run: () => useEditorCommands.getState().request("toggleFold"),
      },
      {
        id: "editor:fold-all",
        label: "editor.folding.foldAll",
        run: () => useEditorCommands.getState().request("foldAll"),
      },
      {
        id: "editor:unfold-all",
        label: "editor.folding.unfoldAll",
        run: () => useEditorCommands.getState().request("unfoldAll"),
      },
      {
        id: "note-composer:merge-file",
        label: "composer.merge",
        run: actions.mergeNote,
      },
      {
        id: "note-composer:split-file",
        label: "composer.extract",
        run: () => useEditorCommands.getState().request("extract"),
      },
      {
        id: "templates:insert-template",
        label: "templates.insert",
        run: () => useEditorCommands.getState().request("template"),
      },
      {
        id: "editor:attach-file",
        label: "images.attach",
        run: () => useEditorCommands.getState().request("attachment"),
      },
      {
        id: "slides:start",
        label: "slides.start",
        run: () => useEditorCommands.getState().request("slides"),
      },
      {
        id: "audio-recorder:start",
        label: "recorder.toggle",
        run: () => useEditorCommands.getState().request("record"),
      },
    );
    if (canOpenWindows) {
      commands.push({
        id: "workspace:move-to-new-window",
        label: "tabs.moveToNewWindow",
        run: () => {
          const selected = useVault.getState().selected;
          if (selected !== null) {
            void reportingErrors(() => moveToNewWindow(selected));
          }
        },
      });
    }
    if (canPrint) {
      commands.push({
        id: "workspace:export-pdf",
        label: "exportPdf.command",
        run: () => useEditorCommands.getState().request("exportPdf"),
      });
    }
  }
  return commands;
}
