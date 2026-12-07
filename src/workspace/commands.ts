import { useEditorCommands } from "../notes/store/editorCommandStore";
import { useVault } from "../notes/store/vaultStore";
import { createUniqueNote, openDailyNote } from "../notes/ui/datedNote";
import { openRandomNote } from "../notes/ui/randomNote";
import { reportingErrors } from "../shared/ui/notificationStore";
import { useSync } from "../sync/store/syncStore";

export type Command = {
  id: string;
  label: string;
  hotkey?: string;
  run: () => void;
};

export type ShellActions = {
  openSwitcher: () => void;
  openSearch: () => void;
  openSettings: () => void;
  chooseBranch: () => void;
  mergeNote: () => void;
  create: (kind: "newNote" | "newFolder" | "newBase") => void;
};

export function shellCommands(
  actions: ShellActions,
  noteOpen: boolean,
  canPrint = false,
): Command[] {
  const commands: Command[] = [
    {
      id: "switcher:open",
      label: "commands.openSwitcher",
      hotkey: "Mod+O",
      run: actions.openSwitcher,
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
      id: "app:open-settings",
      label: "settings.title",
      run: actions.openSettings,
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
        id: "audio-recorder:start",
        label: "recorder.toggle",
        run: () => useEditorCommands.getState().request("record"),
      },
    );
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
