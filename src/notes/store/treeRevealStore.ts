import { create } from "zustand";

type TreeRevealState = {
  request: { path: string; id: number } | null;
  reveal: (path: string) => void;
};

export const useTreeReveal = create<TreeRevealState>((set, get) => ({
  request: null,
  reveal: (path) =>
    set({ request: { path, id: (get().request?.id ?? 0) + 1 } }),
}));
