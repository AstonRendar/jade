import { create } from "zustand";
import type { SearchOrderView } from "../../shared/bindings/SearchOrderView";

type SearchState = {
  open: boolean;
  query: string;
  show: (query?: string) => void;
  close: () => void;
  setQuery: (query: string) => void;
  order: SearchOrderView;
  setOrder: (order: SearchOrderView) => void;
};

export const useSearch = create<SearchState>((set, get) => ({
  open: false,
  query: "",
  show: (query) => set({ open: true, query: query ?? get().query }),
  close: () => set({ open: false }),
  setQuery: (query) => set({ query }),
  order: "fileName",
  setOrder: (order) => set({ order }),
}));
