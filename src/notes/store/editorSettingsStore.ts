import { create } from "zustand";
import type { EditorSettingsView } from "../../shared/bindings/EditorSettingsView";
import { notesGateway } from "../gateway/notesGateway";

export type EditorSettingKey = "spellcheck" | "vimMode";

type EditorSettingsState = EditorSettingsView & {
  load: () => Promise<void>;
  change: (key: EditorSettingKey, enabled: boolean) => Promise<void>;
};

export const useEditorSettings = create<EditorSettingsState>((set) => ({
  spellcheck: true,
  vimMode: false,
  load: async () => set(await notesGateway.getEditorSettings()),
  change: async (key, enabled) => {
    await notesGateway.setEditorSetting(key, enabled);
    set({ [key]: enabled });
  },
}));
