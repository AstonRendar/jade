import { create } from "zustand";

export type EditorCommand =
  | "template"
  | "attachment"
  | "record"
  | "exportPdf"
  | "slides"
  | "insertTable"
  | "tableAddRow"
  | "tableAddColumn"
  | "tableDeleteRow"
  | "tableDeleteColumn"
  | "tableAlignLeft"
  | "tableAlignCenter"
  | "tableAlignRight"
  | "search"
  | "replace"
  | "task"
  | "foldAll"
  | "unfoldAll"
  | "toggleFold"
  | "extract";

type EditorCommandsState = {
  pending: EditorCommand | null;
  request: (command: EditorCommand) => void;
  handled: () => void;
};

export const useEditorCommands = create<EditorCommandsState>((set) => ({
  pending: null,
  request: (command) => set({ pending: command }),
  handled: () => set({ pending: null }),
}));
