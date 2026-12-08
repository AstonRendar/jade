import { create } from "zustand";
import type { HotkeyView } from "../../shared/bindings/HotkeyView";
import { notesGateway } from "../gateway/notesGateway";

type HotkeysState = {
  custom: Record<string, HotkeyView[]>;
  load: () => Promise<void>;
  change: (command: string, hotkeys: HotkeyView[] | null) => Promise<void>;
};

export const useHotkeys = create<HotkeysState>((set, get) => ({
  custom: {},
  load: async () => {
    const commands = await notesGateway.getHotkeys();
    set({
      custom: Object.fromEntries(
        commands.map(({ command, hotkeys }) => [command, hotkeys]),
      ),
    });
  },
  change: async (command, hotkeys) => {
    await notesGateway.setHotkeys(command, hotkeys);
    const others = Object.entries(get().custom).filter(
      ([id]) => id !== command,
    );
    set({
      custom: Object.fromEntries(
        hotkeys === null ? others : [...others, [command, hotkeys]],
      ),
    });
  },
}));
