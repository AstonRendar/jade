import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { cleanup, render, screen } from "@testing-library/react";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { Preview } from "../editor/Preview";

const SOURCE =
  "Intro\n\n![[Books.base#Read]]\n\n```base\nviews: []\n```\n\n![[Gone.base]]\n";

function table(name: string): BaseTableView {
  return {
    views: [{ name: "Read", kind: "table" }],
    view: 0,
    columns: [{ key: "file.name", displayName: null, width: null }],
    rows: [
      {
        path: `${name}.md`,
        group: { type: "null" },
        image: { type: "null" },
        cells: [{ type: "text", value: name }],
      },
    ],
    groupBy: null,
    cards: { size: null, fitContain: false, aspectRatio: null },
    summaries: [null],
    total: 1,
    settings: {
      kind: "table",
      name: "Read",
      order: ["file.name"],
      sort: [],
      filters: { type: "none" },
      groupBy: null,
      limit: null,
    },
  };
}

describe("embedded bases", () => {
  let queries: Array<Record<string, unknown>>;

  beforeEach(() => {
    resetStores();
    queries = [];
    mockIPC(
      (command, args) => {
        const values = (args ?? {}) as Record<string, unknown>;
        switch (command) {
          case "notes_resolve_files":
            return (values.targets as string[]).map((target) => ({
              target,
              path: target === "Books.base" ? "Library/Books.base" : null,
            }));
          case "notes_query_embedded_base": {
            queries.push(values);
            const base = values.base as { file?: string };
            return table(base.file ? "Dune" : "Ana");
          }
          default:
            return null;
        }
      },
      { shouldMockEvents: true },
    );
  });

  afterEach(async () => {
    cleanup();
    await new Promise((resolve) => setTimeout(resolve, 0));
    clearMocks();
  });

  it("shows bases embedded in the note with the note as this", async () => {
    // Arrange
    const i18n = await createI18n("en");

    // Act
    render(
      <I18nextProvider i18n={i18n}>
        <Preview path="Diary.md" source={SOURCE} onFollow={() => {}} />
      </I18nextProvider>,
    );

    // Assert
    expect(await screen.findByText("Dune")).toBeInTheDocument();
    expect(await screen.findByText("Ana")).toBeInTheDocument();
    expect(
      await screen.findByText("“Gone.base” was not found."),
    ).toBeInTheDocument();
    expect(queries).toEqual(
      expect.arrayContaining([
        {
          note: "Diary.md",
          base: { file: "Library/Books.base" },
          view: "Read",
        },
        { note: "Diary.md", base: { code: "views: []\n" }, view: null },
      ]),
    );
    expect(screen.queryByRole("heading", { name: "Diary" })).toBeNull();
  });
});
