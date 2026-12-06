import type { BookmarkView } from "../../shared/bindings/BookmarkView";
import { bodyOf, headingsOf } from "../editor/outline";
import { useEditor } from "../store/editorStore";
import { useReveal } from "../store/revealStore";
import { useSearch } from "../store/searchStore";
import { useVault } from "../store/vaultStore";

export function openBookmark(bookmark: BookmarkView) {
  if (bookmark.kind === "search" && bookmark.query) {
    useSearch.getState().show(bookmark.query);
  } else if (bookmark.kind === "folder" && bookmark.path) {
    useSearch.getState().show(`${bookmark.path}/`);
  } else if (bookmark.kind === "file" && bookmark.path) {
    useVault.getState().select(bookmark.path);
    const heading = bookmark.subpath?.replace(/^#/, "");
    if (heading) {
      revealWhenLoaded(bookmark.path, heading);
    }
  }
}

function revealWhenLoaded(path: string, heading: string) {
  const reveal = () => {
    const { path: open, draft } = useEditor.getState();
    if (open !== path) {
      return false;
    }
    const headings = headingsOf(bodyOf(draft));
    const index = headings.findIndex((candidate) => candidate.text === heading);
    const target = headings[index];
    if (target) {
      useReveal.getState().reveal(target.line, index);
    }
    return true;
  };
  if (!reveal()) {
    const stop = useEditor.subscribe(() => reveal() && stop());
  }
}

export function bookmarkLabel(bookmark: BookmarkView) {
  if (bookmark.title) {
    return bookmark.title;
  }
  if (bookmark.query) {
    return bookmark.query;
  }
  const name =
    (bookmark.path ?? "").split("/").pop()?.replace(/\.md$/, "") ?? "";
  return bookmark.subpath
    ? `${name} › ${bookmark.subpath.replace(/^#/, "")}`
    : name;
}
