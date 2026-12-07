import { create } from "zustand";
import { notesGateway } from "../gateway/notesGateway";

type PinnedCommandsState = {
  ids: string[];
  load: () => Promise<void>;
  toggle: (id: string) => Promise<void>;
};

export const usePinnedCommands = create<PinnedCommandsState>((set, get) => ({
  ids: [],
  load: async () => set({ ids: await notesGateway.getPinnedCommands() }),
  toggle: async (id) => {
    const current = get().ids;
    const ids = current.includes(id)
      ? current.filter((pinned) => pinned !== id)
      : [...current, id];
    await notesGateway.setPinnedCommands(ids);
    set({ ids });
  },
}));
