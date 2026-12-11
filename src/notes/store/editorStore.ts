import { createContext, useContext } from "react";
import { create, useStore, type StoreApi } from "zustand";
import { createStore } from "zustand/vanilla";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";

export const AUTOSAVE_DELAY_MS = 600;

type EditorState = {
  path: string | null;
  saved: string;
  draft: string;
  isDirty: () => boolean;
  load: (path: string) => Promise<void>;
  edit: (text: string) => void;
  flush: () => Promise<void>;
  reloadIfChanged: (paths: string[]) => Promise<void>;
  answerFlushRequest: (id: number) => Promise<void>;
  reset: () => void;
};

type Editor = StoreApi<EditorState>;

const editors = new Map<string, Editor>();
const useActiveEditor = create<{ key: string }>(() => ({ key: "" }));

/** The editor `useEditor` reads inside a pane; the active one outside any pane. */
export const EditorContext = createContext<string | null>(null);

export function editorFor(key: string): Editor {
  const existing = editors.get(key);
  if (existing) {
    return existing;
  }
  const editor = createEditor();
  editors.set(key, editor);
  return editor;
}

export function setActiveEditor(key: string) {
  useActiveEditor.setState({ key });
}

export function isActiveEditor(key: string | null): boolean {
  return key === null || useActiveEditor.getState().key === key;
}

/** Saves and drops the editors no pane shows any more. */
export async function keepEditors(keys: string[]) {
  for (const [key, editor] of [...editors]) {
    if (!keys.includes(key)) {
      editors.delete(key);
      await editor.getState().flush();
      editor.getState().reset();
    }
  }
}

export async function flushEditors() {
  for (const editor of [...editors.values()]) {
    await editor.getState().flush();
  }
}

export async function reloadEditors(paths: string[]) {
  for (const editor of [...editors.values()]) {
    await editor.getState().reloadIfChanged(paths);
  }
}

export function resetEditors() {
  for (const editor of editors.values()) {
    editor.getState().reset();
  }
  editors.clear();
}

function activeEditor(): Editor {
  return editorFor(useActiveEditor.getState().key);
}

function showing(path: string, except: Editor): Editor[] {
  return [...editors.values()].filter(
    (editor) => editor !== except && editor.getState().path === path,
  );
}

function createEditor(): Editor {
  let autosave: ReturnType<typeof setTimeout> | undefined;
  const cancelAutosave = () => {
    clearTimeout(autosave);
    autosave = undefined;
  };
  const editor: Editor = createStore<EditorState>((set, get) => ({
    path: null,
    saved: "",
    draft: "",
    isDirty: () => get().draft !== get().saved,
    load: async (path) => {
      await get().flush();
      const [sibling] = showing(path, editor);
      if (sibling) {
        const { saved, draft } = sibling.getState();
        set({ path, saved, draft });
        return;
      }
      const content = await notesGateway.readNote(path);
      set({ path, saved: content, draft: content });
    },
    edit: (text) => {
      set({ draft: text });
      const { path } = get();
      if (path !== null) {
        for (const sibling of showing(path, editor)) {
          sibling.setState({ draft: text });
        }
      }
      cancelAutosave();
      autosave = setTimeout(() => {
        void reportingErrors(() => get().flush());
      }, AUTOSAVE_DELAY_MS);
    },
    flush: async () => {
      cancelAutosave();
      const { path, draft } = get();
      if (path === null || !get().isDirty()) {
        return;
      }
      await notesGateway.saveNote(path, draft);
      for (const shown of [editor, ...showing(path, editor)]) {
        if (shown.getState().path === path) {
          shown.setState({ saved: draft });
        }
      }
    },
    reloadIfChanged: async (paths) => {
      const { path } = get();
      if (path === null || !paths.includes(path) || get().isDirty()) {
        return;
      }
      const content = await notesGateway.readNote(path);
      if (get().path === path && !get().isDirty()) {
        set({ saved: content, draft: content });
      }
    },
    answerFlushRequest: async (id) => {
      await reportingErrors(() => flushEditors());
      await notesGateway.acknowledgeFlush(id);
    },
    reset: () => {
      cancelAutosave();
      set({ path: null, saved: "", draft: "" });
    },
  }));
  return editor;
}

function useEditorState<T>(selector: (state: EditorState) => T): T {
  const key = useContext(EditorContext);
  const active = useActiveEditor((state) => state.key);
  return useStore(editorFor(key ?? active), selector);
}

/** The editor of the pane it is used in, or of the active pane. */
export const useEditor = Object.assign(useEditorState, {
  getState: () => activeEditor().getState(),
  setState: (change: Partial<EditorState>) => activeEditor().setState(change),
  subscribe: (listener: (state: EditorState, previous: EditorState) => void) =>
    activeEditor().subscribe(listener),
});
