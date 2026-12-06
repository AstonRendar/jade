import { create } from "zustand";

export type RevealRequest = { line: number; heading: number; id: number };

type RevealState = {
  request: RevealRequest | null;
  reveal: (line: number, heading: number) => void;
};

export const useReveal = create<RevealState>((set, get) => ({
  request: null,
  reveal: (line, heading) =>
    set({ request: { line, heading, id: (get().request?.id ?? 0) + 1 } }),
}));
