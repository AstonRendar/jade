import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import {
  cleanup,
  createEvent,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { BookmarkView } from "../../shared/bindings/BookmarkView";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { useBookmarks } from "../store/bookmarkStore";
import { useEditor } from "../store/editorStore";
import { useReveal } from "../store/revealStore";
import { useSearch } from "../store/searchStore";
import { useVault } from "../store/vaultStore";
import { BookmarksPanel } from "./BookmarksPanel";
import { OutlinePanel } from "./OutlinePanel";
import { SearchPanel } from "./SearchPanel";

const NOTE = "# Torre\nTexto\n## Origen\n";

function bookmark(fields: Partial<BookmarkView>): BookmarkView {
  return {
    kind: "file",
    title: null,
    path: null,
    subpath: null,
    query: null,
    items: [],
    ...fields,
  };
}

describe("bookmarks", () => {
  let calls: Array<{ command: string; args: Record<string, unknown> }>;
  let items: BookmarkView[];

  beforeEach(() => {
    resetStores();
    calls = [];
    items = [
      bookmark({ path: "Torre.md", subpath: "#Origen" }),
      bookmark({
        kind: "group",
        title: "Lecturas",
        items: [bookmark({ path: "libros/Ana.md" })],
      }),
      bookmark({ kind: "search", query: "tag:#idea" }),
      bookmark({ kind: "folder", path: "libros" }),
    ];
    mockIPC((command, args) => {
      calls.push({ command, args: (args ?? {}) as Record<string, unknown> });
      switch (command) {
        case "notes_list_bookmarks":
          return items;
        case "notes_read_note":
          return NOTE;
        case "notes_search":
        case "notes_list_entries":
          return [];
        default:
          return null;
      }
    });
  });

  afterEach(() => {
    cleanup();
    clearMocks();
  });

  it("shows groups and opens notes at their heading, searches and folders", async () => {
    // Arrange
    await useBookmarks.getState().load();
    await renderWith(<BookmarksPanel />);

    // Act
    const labels = screen
      .getAllByRole("treeitem")
      .map((item) => item.getAttribute("aria-label"));
    await userEvent.click(
      screen.getByRole("button", { name: "Torre › Origen" }),
    );
    await useEditor.getState().load("Torre.md");
    const reveal = useReveal.getState().request;
    await userEvent.click(screen.getByRole("button", { name: "tag:#idea" }));
    const search = useSearch.getState().query;
    await userEvent.click(screen.getByRole("button", { name: "libros" }));

    // Assert
    expect(labels).toEqual([
      "Torre › Origen",
      "Lecturas",
      "Ana",
      "tag:#idea",
      "libros",
    ]);
    expect(useVault.getState().selected).toBe("Torre.md");
    expect(reveal).toMatchObject({ line: 3, heading: 1 });
    expect(search).toBe("tag:#idea");
    expect(useSearch.getState().query).toBe("libros/");
  });

  it("removes bookmarks, creates groups and moves bookmarks by dragging", async () => {
    // Arrange
    await useBookmarks.getState().load();
    await renderWith(<BookmarksPanel />);

    // Act
    await userEvent.click(
      screen.getByRole("button", { name: "Remove bookmark Ana" }),
    );
    await userEvent.click(screen.getByRole("button", { name: "New group" }));
    await userEvent.type(screen.getByRole("textbox"), "Más tarde{Enter}");
    drag("tag:#idea", "Lecturas");
    drag("libros", "Torre › Origen");

    // Assert
    await waitFor(() =>
      expect(mutations()).toEqual([
        ["notes_remove_bookmark", { position: [1, 0] }],
        [
          "notes_add_bookmark",
          {
            bookmark: {
              kind: "group",
              target: "Más tarde",
              subpath: null,
              group: [],
            },
          },
        ],
        ["notes_move_bookmark", { from: [2], to: [1, 1] }],
        ["notes_move_bookmark", { from: [3], to: [0] }],
      ]),
    );
  });

  it("bookmarks a heading from the outline and a search from the search panel", async () => {
    // Arrange
    useEditor.setState({ path: "Torre.md", saved: NOTE, draft: NOTE });
    useSearch.getState().show("plan");
    await renderWith(
      <>
        <OutlinePanel />
        <SearchPanel />
      </>,
    );

    // Act
    fireEvent.contextMenu(screen.getByRole("button", { name: "Origen" }));
    await userEvent.click(
      screen.getByRole("menuitem", { name: "Bookmark heading" }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: "Bookmark this search" }),
    );

    // Assert
    await waitFor(() =>
      expect(mutations()).toEqual([
        [
          "notes_add_bookmark",
          {
            bookmark: {
              kind: "file",
              target: "Torre.md",
              subpath: "#Origen",
              group: [],
            },
          },
        ],
        [
          "notes_add_bookmark",
          {
            bookmark: {
              kind: "search",
              target: "plan",
              subpath: null,
              group: [],
            },
          },
        ],
      ]),
    );
  });

  function mutations() {
    return calls
      .filter(({ command }) =>
        [
          "notes_add_bookmark",
          "notes_remove_bookmark",
          "notes_move_bookmark",
        ].includes(command),
      )
      .map(({ command, args }) => [command, args]);
  }

  function drag(from: string, to: string) {
    const data = new Map<string, string>();
    const dataTransfer = {
      setData: (type: string, value: string) => data.set(type, value),
      getData: (type: string) => data.get(type) ?? "",
    };
    const row = (label: string) =>
      screen.getByRole("treeitem", { name: label })
        .firstElementChild as Element;
    fireEvent(
      row(from),
      withData(createEvent.dragStart(row(from)), dataTransfer),
    );
    fireEvent(row(to), withData(createEvent.drop(row(to)), dataTransfer));
  }

  function withData(event: Event, dataTransfer: object) {
    Object.defineProperty(event, "dataTransfer", { value: dataTransfer });
    return event;
  }

  async function renderWith(panel: ReactNode) {
    const i18n = await createI18n("en");
    render(<I18nextProvider i18n={i18n}>{panel}</I18nextProvider>);
  }
});
