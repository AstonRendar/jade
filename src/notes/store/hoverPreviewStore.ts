import { create } from "zustand";

export const HIDE_DELAY_MS = 300;

export type HoverPreviewRequest = { target: string; x: number; y: number };

type HoverPreviewState = {
  request: HoverPreviewRequest | null;
  show: (target: string, x: number, y: number) => void;
  leave: () => void;
  keep: () => void;
  hide: () => void;
};

let hiding: ReturnType<typeof setTimeout> | undefined;

export const useHoverPreview = create<HoverPreviewState>((set, get) => ({
  request: null,
  show: (target, x, y) => {
    clearTimeout(hiding);
    if (get().request?.target !== target) {
      set({ request: { target, x, y } });
    }
  },
  leave: () => {
    clearTimeout(hiding);
    if (get().request !== null) {
      hiding = setTimeout(() => set({ request: null }), HIDE_DELAY_MS);
    }
  },
  keep: () => clearTimeout(hiding),
  hide: () => {
    clearTimeout(hiding);
    set({ request: null });
  },
}));
