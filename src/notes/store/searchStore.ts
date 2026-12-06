import { create } from "zustand";

type SearchState = {
  open: boolean;
  query: string;
  show: (query?: string) => void;
  close: () => void;
  setQuery: (query: string) => void;
};

export const useSearch = create<SearchState>((set, get) => ({
  open: false,
  query: "",
  show: (query) => set({ open: true, query: query ?? get().query }),
  close: () => set({ open: false }),
  setQuery: (query) => set({ query }),
}));
