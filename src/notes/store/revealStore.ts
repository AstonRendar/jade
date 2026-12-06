import { create } from "zustand";

export type RevealRequest = {
  line: number;
  heading: number;
  offset: number | null;
  id: number;
};

type RevealState = {
  request: RevealRequest | null;
  reveal: (line: number, heading: number) => void;
  place: (offset: number) => void;
};

export const useReveal = create<RevealState>((set, get) => ({
  request: null,
  reveal: (line, heading) =>
    set({
      request: {
        line,
        heading,
        offset: null,
        id: (get().request?.id ?? 0) + 1,
      },
    }),
  place: (offset) =>
    set({
      request: {
        line: 0,
        heading: -1,
        offset,
        id: (get().request?.id ?? 0) + 1,
      },
    }),
}));
