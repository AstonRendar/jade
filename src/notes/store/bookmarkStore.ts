import { create } from "zustand";
import type { BookmarkView } from "../../shared/bindings/BookmarkView";
import type { NewBookmarkView } from "../../shared/bindings/NewBookmarkView";
import { notesGateway } from "../gateway/notesGateway";

type BookmarkState = {
  items: BookmarkView[];
  load: () => Promise<void>;
  add: (
    bookmark: Omit<NewBookmarkView, "group">,
    group?: number[],
  ) => Promise<void>;
  remove: (position: number[]) => Promise<void>;
  move: (from: number[], to: number[]) => Promise<void>;
};

export const useBookmarks = create<BookmarkState>((set, get) => ({
  items: [],
  load: async () => set({ items: await notesGateway.listBookmarks() }),
  add: async (bookmark, group = []) => {
    await notesGateway.addBookmark({ ...bookmark, group });
    await get().load();
  },
  remove: async (position) => {
    await notesGateway.removeBookmark(position);
    await get().load();
  },
  move: async (from, to) => {
    await notesGateway.moveBookmark(from, to);
    await get().load();
  },
}));

export function findFileBookmark(
  items: BookmarkView[],
  path: string,
  parent: number[] = [],
): number[] | null {
  for (const [index, item] of items.entries()) {
    const position = [...parent, index];
    if (item.kind === "file" && item.path === path && !item.subpath) {
      return position;
    }
    const nested = findFileBookmark(item.items, path, position);
    if (nested) {
      return nested;
    }
  }
  return null;
}
