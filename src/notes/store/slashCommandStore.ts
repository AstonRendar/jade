import { create } from "zustand";

export type SlashCommand = { id: string; label: string; run: () => void };

type SlashCommandsState = {
  commands: SlashCommand[];
  register: (commands: SlashCommand[]) => void;
};

export const useSlashCommands = create<SlashCommandsState>((set) => ({
  commands: [],
  register: (commands) => set({ commands }),
}));
