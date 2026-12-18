import { create } from "zustand";
import type { EntryView } from "../../shared/bindings/EntryView";
import type { VaultView } from "../../shared/bindings/VaultView";
import { syncGateway } from "../../sync/gateway/syncGateway";
import { notesGateway } from "../gateway/notesGateway";
import {
  flushEditors,
  keepEditors,
  reloadEditors,
  setActiveEditor,
} from "./editorStore";
import {
  editorKey,
  insertTab,
  movedTab,
  newPane,
  openTabIn,
  renamedIn,
  selectIn,
  withoutTabs,
  type Pane,
  type SplitDirection,
} from "./panes";
import {
  readLayout,
  writeLayout,
  type Layout as SavedLayout,
} from "./tabMemory";

export type { Pane, SplitDirection } from "./panes";

type Layout = {
  panes: Pane[];
  activePane: number;
  direction: SplitDirection;
  selected: string | null;
  tabs: string[];
};

type VaultState = Layout & {
  vault: VaultView | null;
  entries: EntryView[];
  open: (path: string) => Promise<void>;
  createVault: (parent: string, name: string) => Promise<void>;
  clone: (url: string, parent: string) => Promise<void>;
  refresh: () => Promise<void>;
  select: (path: string) => void;
  openInNewTab: (path: string) => void;
  closeTab: (path: string) => void;
  closeOtherTabs: (path: string) => void;
  closeAllTabs: () => void;
  cycleTab: (step: number) => void;
  split: (direction: SplitDirection, path?: string) => void;
  focusPane: (id: number) => void;
  moveTabToPane: (
    path: string,
    from: number,
    to: number,
    before: string | null,
  ) => void;
  toggleStacked: (id: number) => void;
  restoreLayout: (saved: SavedLayout) => void;
  closePane: (id: number) => void;
  createNote: (folder: string | null, title: string) => Promise<void>;
  createBase: (folder: string | null, name: string) => Promise<void>;
  createCanvas: (folder: string | null, name: string) => Promise<void>;
  addNoteToBase: (
    base: string,
    view: string | null,
    title: string,
  ) => Promise<void>;
  createFolder: (path: string) => Promise<void>;
  rename: (from: string, to: string) => Promise<void>;
  closeMissingTabs: () => void;
  remove: (path: string) => Promise<void>;
  merge: (source: string, target: string) => Promise<void>;
  close: () => void;
};

export const useVault = create<VaultState>((set, get) => {
  const changeActive = (change: (pane: Pane) => Pane) =>
    set(({ panes, activePane, direction }) =>
      layout(
        panes.map((pane) => (pane.id === activePane ? change(pane) : pane)),
        activePane,
        direction,
      ),
    );
  const changeEvery = (change: (pane: Pane) => Pane) =>
    set(({ panes, activePane, direction }) =>
      layout(panes.map(change), activePane, direction),
    );
  return {
    vault: null,
    entries: [],
    ...emptyLayout(),
    open: async (path) => {
      const vault = await notesGateway.openVault(path);
      set(opened(vault, await notesGateway.listEntries()));
    },
    createVault: async (parent, name) => {
      const vault = await notesGateway.createVault(parent, name);
      set(opened(vault, await notesGateway.listEntries()));
    },
    clone: async (url, parent) => {
      const vault = await syncGateway.cloneRepository(url, parent);
      set(opened(vault, await notesGateway.listEntries()));
    },
    refresh: async () => {
      if (get().vault) {
        set({ entries: await notesGateway.listEntries() });
      }
    },
    select: (path) => changeActive((pane) => selectIn(pane, path)),
    openInNewTab: (path) => changeActive((pane) => openTabIn(pane, path)),
    closeTab: (path) =>
      changeActive((pane) => withoutTabs(pane, (tab) => tab === path)),
    closeOtherTabs: (path) =>
      changeActive((pane) => ({ ...pane, tabs: [path], selected: path })),
    closeAllTabs: () =>
      changeActive((pane) => ({ ...pane, tabs: [], selected: null })),
    cycleTab: (step) =>
      changeActive((pane) => {
        if (pane.tabs.length === 0) {
          return pane;
        }
        const index =
          pane.selected === null ? 0 : pane.tabs.indexOf(pane.selected);
        const next = (index + step + pane.tabs.length) % pane.tabs.length;
        return { ...pane, selected: pane.tabs[next] ?? null };
      }),
    split: (direction, path) =>
      set(({ panes, activePane, selected }) => {
        const opened = path ?? selected;
        const pane = newPane(opened === null ? [] : [opened], opened);
        const at = panes.findIndex((candidate) => candidate.id === activePane);
        return layout(
          [...panes.slice(0, at + 1), pane, ...panes.slice(at + 1)],
          pane.id,
          panes.length === 1 ? direction : get().direction,
        );
      }),
    focusPane: (id) =>
      set(({ panes, direction }) => layout(panes, id, direction)),
    moveTabToPane: (path, from, to, before) =>
      set(({ panes, direction }) => {
        if (from === to) {
          return layout(
            panes.map((pane) =>
              pane.id === to ? movedTab(pane, path, before) : pane,
            ),
            to,
            direction,
          );
        }
        return layout(
          panes.map((pane) => {
            if (pane.id === from) {
              return withoutTabs(pane, (tab) => tab === path);
            }
            return pane.id === to
              ? insertTab(
                  withoutTabs(pane, (tab) => tab === path),
                  path,
                  before,
                )
              : pane;
          }),
          to,
          direction,
        );
      }),
    toggleStacked: (id) =>
      set(({ panes, activePane, direction }) =>
        layout(
          panes.map((pane) =>
            pane.id === id ? { ...pane, stacked: !pane.stacked } : pane,
          ),
          activePane,
          direction,
        ),
      ),
    restoreLayout: (saved) => set(restored(saved, get().entries)),
    closePane: (id) =>
      set(({ panes, activePane, direction }) =>
        layout(
          panes.filter((pane) => pane.id !== id),
          activePane,
          direction,
        ),
      ),
    createNote: async (folder, title) => {
      const path = await notesGateway.createNote(folder, title, get().selected);
      await get().refresh();
      get().select(path);
    },
    createBase: async (folder, name) => {
      const path = await notesGateway.createBase(folder, name);
      await get().refresh();
      get().select(path);
    },
    createCanvas: async (folder, name) => {
      const path = await notesGateway.createCanvas(folder, name);
      await get().refresh();
      get().select(path);
    },
    addNoteToBase: async (base, view, title) => {
      const path = await notesGateway.addNoteToBase(base, view, title);
      await get().refresh();
      get().select(path);
    },
    createFolder: async (path) => {
      await notesGateway.createFolder(path);
      await get().refresh();
    },
    rename: async (from, to) => {
      await flushEditors();
      await notesGateway.renameEntry(from, to);
      await get().refresh();
      changeEvery((pane) => renamedIn(pane, from, to));
    },
    closeMissingTabs: () => {
      const existing = new Set(get().entries.map((entry) => entry.path));
      changeEvery((pane) => withoutTabs(pane, (tab) => !existing.has(tab)));
    },
    remove: async (path) => {
      await notesGateway.deleteEntry(path);
      await get().refresh();
      changeEvery((pane) =>
        withoutTabs(pane, (tab) => tab === path || tab.startsWith(`${path}/`)),
      );
    },
    merge: async (source, target) => {
      await flushEditors();
      await notesGateway.mergeNote(source, target);
      await get().refresh();
      changeEvery((pane) => renamedIn(pane, source, target));
      changeActive((pane) => selectIn(pane, target));
      await reloadEditors([target]);
    },
    close: () => set({ vault: null, entries: [], ...emptyLayout() }),
  };
});

setActiveEditor(activeEditorKey(useVault.getState()));

useVault.subscribe((state, previous) => {
  setActiveEditor(activeEditorKey(state));
  if (state.panes !== previous.panes) {
    void keepEditors(
      state.panes.flatMap((pane) =>
        pane.stacked
          ? pane.tabs.map((tab) => editorKey(pane, tab))
          : [editorKey(pane)],
      ),
    );
  }
  if (
    state.vault !== null &&
    state.vault === previous.vault &&
    (state.panes !== previous.panes || state.activePane !== previous.activePane)
  ) {
    writeLayout(state.vault.path, savedLayout(state));
  }
});

function activeEditorKey({ panes, activePane }: Layout): string {
  const pane = panes.find((candidate) => candidate.id === activePane);
  return pane ? editorKey(pane) : "";
}

function emptyLayout(): Layout {
  return layout([newPane()], -1, "row");
}

function layout(
  panes: Pane[],
  activePane: number,
  direction: SplitDirection,
): Layout {
  const open = panes.filter((pane) => pane.tabs.length > 0);
  const first = panes[0] ?? newPane();
  const shown = open.length > 0 ? open : [first];
  const position = panes.findIndex((pane) => pane.id === activePane);
  const before = panes
    .slice(0, Math.max(position, 0) + 1)
    .reverse()
    .find((pane) => shown.includes(pane));
  const active = before ?? shown[0] ?? first;
  return {
    panes: shown,
    activePane: active.id,
    direction,
    selected: active.selected,
    tabs: active.tabs,
  };
}

/** The panes of the main area as they are saved: in `localStorage` or as a workspace. */
export function savedLayout({
  panes,
  activePane,
  direction,
}: Layout): SavedLayout {
  return {
    panes: panes.map(({ tabs, selected, stacked }) => ({
      tabs,
      selected,
      stacked,
    })),
    active: Math.max(
      panes.findIndex((pane) => pane.id === activePane),
      0,
    ),
    direction,
  };
}

function opened(vault: VaultView, entries: EntryView[]) {
  return { vault, entries, ...restored(readLayout(vault.path), entries) };
}

function restored(saved: SavedLayout, entries: EntryView[]): Layout {
  const existing = new Set(entries.map((entry) => entry.path));
  const panes = saved.panes.map((pane) =>
    withoutTabs(
      newPane(pane.tabs, pane.selected, pane.stacked),
      (tab) => !existing.has(tab),
    ),
  );
  const active = panes[saved.active] ?? panes[0];
  return layout(
    panes.length > 0 ? panes : [newPane()],
    active?.id ?? -1,
    saved.direction,
  );
}
