import { clearMocks, mockConvertFileSrc, mockIPC } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import type { CellView } from "../../shared/bindings/CellView";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { useVault } from "../store/vaultStore";
import { BaseView } from "./BaseView";
import { compareCells } from "./compareCells";

const TABLE: BaseTableView = {
  views: [
    { name: "Characters", kind: "table" },
    { name: "Everything", kind: "table" },
  ],
  view: 0,
  columns: [
    { key: "file.name", displayName: null, width: 200 },
    { key: "tipo", displayName: "Type", width: null },
    { key: "note.edad", displayName: null, width: null },
    { key: "file.tags", displayName: null, width: null },
    { key: "mentor", displayName: null, width: null },
    { key: "activo", displayName: null, width: null },
    { key: "file.mtime", displayName: null, width: null },
    { key: "formula.self", displayName: null, width: null },
  ],
  rows: [
    {
      path: "Characters/Ana.md",
      group: { type: "null" },
      image: { type: "null" },
      cells: [
        { type: "text", value: "Ana.md" },
        { type: "text", value: "personaje" },
        { type: "number", value: 42 },
        { type: "list", items: [{ type: "text", value: "saga" }] },
        { type: "link", target: "Bruno", label: null },
        { type: "boolean", value: true },
        { type: "date", milliseconds: 1767225600000 },
        { type: "file", path: "Characters/Ana.md" },
      ],
    },
    {
      path: "Places/Tower.md",
      group: { type: "null" },
      image: { type: "null" },
      cells: [
        { type: "text", value: "Tower.md" },
        { type: "text", value: "lugar" },
        { type: "null" },
        { type: "list", items: [] },
        { type: "null" },
        { type: "boolean", value: false },
        { type: "date", milliseconds: 1767225600000 },
        { type: "file", path: "Places/Tower.md" },
      ],
    },
  ],
  groupBy: null,
  cards: { size: null, fitContain: false, aspectRatio: null },
  summaries: [
    null,
    null,
    { name: "Average", value: { type: "number", value: 21.5 } },
    null,
    null,
    { name: "Checked", value: { type: "number", value: 1 } },
    null,
    null,
  ],
  total: 2,
  settings: {
    kind: "table",
    name: "Characters",
    order: ["file.name", "tipo"],
    sort: [],
    filters: { type: "all", conditions: ['tipo == "personaje"'] },
    groupBy: null,
    limit: null,
  },
};

const GROUPED: BaseTableView = {
  ...TABLE,
  columns: [{ key: "file.name", displayName: null, width: null }],
  groupBy: "tipo",
  summaries: [null],
  rows: [
    ["Characters/Bruno.md", "personaje"],
    ["Characters/Ana.md", "personaje"],
    ["Places/Tower.md", "lugar"],
    ["Draft.md", null],
  ].map(([path, group]) => ({
    path: path as string,
    group: group ? { type: "text", value: group } : { type: "null" },
    image: { type: "null" },
    cells: [{ type: "text", value: (path as string).split("/").pop() ?? "" }],
  })),
  total: 4,
};

const LAYOUT: BaseTableView = {
  ...TABLE,
  columns: [
    { key: "file.name", displayName: null, width: null },
    { key: "tipo", displayName: "Type", width: null },
  ],
  summaries: [null, null],
  cards: { size: 240, fitContain: true, aspectRatio: 0.75 },
  rows: [
    {
      path: "Characters/Ana.md",
      group: { type: "null" },
      image: { type: "link", target: "ana.png", label: null },
      cells: [
        { type: "text", value: "Ana.md" },
        { type: "text", value: "personaje" },
      ],
    },
    {
      path: "Places/Tower.md",
      group: { type: "null" },
      image: { type: "null" },
      cells: [{ type: "text", value: "Tower.md" }, { type: "null" }],
    },
  ],
};

describe("BaseView", () => {
  let queries: Array<string | null>;
  let followed: string[];
  let failing: boolean;
  let response: BaseTableView;
  let moved: Record<string, unknown>[];
  let edits: Record<string, unknown>[];

  beforeEach(() => {
    resetStores();
    queries = [];
    followed = [];
    failing = false;
    response = TABLE;
    moved = [];
    edits = [];
    mockConvertFileSrc("macos");
    mockIPC(
      (command, args) => {
        const values = (args ?? {}) as Record<string, unknown>;
        if (command === "notes_query_base") {
          queries.push(values.view as string | null);
          if (failing) {
            throw { code: "invalid_base", params: { detail: "views" } };
          }
          return { ...response, view: values.view === "Everything" ? 1 : 0 };
        }
        if (command === "notes_add_note_to_base") {
          edits.push(values);
          return "Characters/Plan.md";
        }
        if (command === "notes_list_entries") {
          return [];
        }
        if (command === "notes_edit_base_view") {
          edits.push(values);
          return 0;
        }
        if (command === "notes_list_properties") {
          return [{ name: "edad", kind: "number", count: 1, values: [] }];
        }
        if (command === "notes_set_note_property") {
          moved.push(values);
          return null;
        }
        if (command === "notes_resolve_files") {
          return (values.targets as string[]).map((target) => ({
            target,
            path: `Recursos/${target}`,
          }));
        }
        if (command === "notes_follow_link") {
          followed.push(values.target as string);
          return { path: "Characters/Bruno.md", created: false };
        }
        return null;
      },
      { shouldMockEvents: true },
    );
  });

  afterEach(async () => {
    cleanup();
    await new Promise((resolve) => setTimeout(resolve, 0));
    clearMocks();
  });

  it("shows the base as a table with labelled columns and formatted cells", async () => {
    // Arrange
    await renderBase();

    // Act
    const table = await screen.findByRole("grid");

    // Assert
    const headers = within(table)
      .getAllByRole("columnheader")
      .map((header) => header.textContent);
    expect(headers).toEqual([
      "File name",
      "Type",
      "edad",
      "Tags",
      "mentor",
      "activo",
      "Modified",
      "self",
    ]);
    expect(screen.getByRole("heading", { name: "Index" })).toBeInTheDocument();
    expect(screen.getByText("2 results")).toBeInTheDocument();
    expect(screen.getByText("saga")).toBeInTheDocument();
    expect(screen.getByText("42")).toBeInTheDocument();
    expect(screen.getAllByRole("checkbox")[0]).toBeChecked();
    const footer = table.querySelector("tfoot") as HTMLElement;
    expect(within(footer).getByText("Average")).toBeInTheDocument();
    expect(within(footer).getByText("21.5")).toBeInTheDocument();
    expect(within(footer).getByText("Checked")).toBeInTheDocument();
  });

  it("opens notes from the file columns and follows links", async () => {
    // Arrange
    await renderBase();
    await screen.findByRole("grid");

    // Act
    await userEvent.click(
      screen.getAllByRole("button", { name: "Tower.md" })[0] as HTMLElement,
    );
    const openedFromName = useVault.getState().selected;
    await userEvent.click(
      screen.getAllByRole("button", { name: "Ana.md" })[1] as HTMLElement,
    );
    const openedFromFile = useVault.getState().selected;
    await userEvent.click(screen.getByRole("button", { name: "Bruno" }));

    // Assert
    expect(openedFromName).toBe("Places/Tower.md");
    expect(openedFromFile).toBe("Characters/Ana.md");
    await waitFor(() => expect(followed).toEqual(["Bruno"]));
  });

  it("sorts by a column ascending, descending and back", async () => {
    // Arrange
    await renderBase();
    await screen.findByRole("grid");
    const typeHeader = screen.getByRole("button", { name: "Type" });

    // Act
    await userEvent.click(typeHeader);
    const ascending = firstColumn();
    await userEvent.click(typeHeader);
    const descending = firstColumn();
    await userEvent.click(typeHeader);
    const unsorted = firstColumn();

    // Assert
    expect(ascending).toEqual(["Tower.md", "Ana.md"]);
    expect(descending).toEqual(["Ana.md", "Tower.md"]);
    expect(unsorted).toEqual(["Ana.md", "Tower.md"]);
  });

  it("groups the rows under collapsible headers and sorts inside each group", async () => {
    // Arrange
    response = GROUPED;
    await renderBase();
    await screen.findByRole("grid");

    // Act
    const headers = screen
      .getAllByRole("button", { expanded: true })
      .map((header) => header.textContent);
    await userEvent.click(screen.getByRole("button", { name: "File name" }));
    const sortedInGroups = firstColumn();
    await userEvent.click(screen.getByRole("button", { name: /^personaje/ }));
    const collapsed = firstColumn();

    // Assert
    expect(headers).toEqual(["personaje2", "lugar1", "No value1"]);
    expect(sortedInGroups).toEqual([
      "Ana.md",
      "Bruno.md",
      "Tower.md",
      "Draft.md",
    ]);
    expect(collapsed).toEqual(["Tower.md", "Draft.md"]);
  });

  it("shows a cards view with cover images and labelled properties", async () => {
    // Arrange
    response = {
      ...LAYOUT,
      views: [{ name: "Gallery", kind: "cards" }],
    };
    await renderBase();

    // Act
    const cards = await screen.findAllByRole("article");

    // Assert
    expect(cards).toHaveLength(2);
    const [ana, tower] = cards as [HTMLElement, HTMLElement];
    await waitFor(() =>
      expect(within(ana).getByRole("img")).toHaveAttribute(
        "src",
        expect.stringContaining("ana.png"),
      ),
    );
    expect(within(ana).getByText("Type")).toBeInTheDocument();
    expect(within(ana).getByText("personaje")).toBeInTheDocument();
    expect(within(tower).queryByRole("img")).not.toBeInTheDocument();
    await userEvent.click(
      within(tower).getByRole("button", { name: "Tower.md" }),
    );
    expect(useVault.getState().selected).toBe("Places/Tower.md");
  });

  it("shows a list view with the other properties beside each file", async () => {
    // Arrange
    response = { ...LAYOUT, views: [{ name: "Index", kind: "list" }] };
    await renderBase();

    // Act
    const items = await screen.findAllByRole("listitem");

    // Assert
    expect(items.map((item) => item.textContent)).toEqual([
      "Ana.mdpersonaje",
      "Tower.md",
    ]);
  });

  it("shows a kanban board by group and moves a card to another column", async () => {
    // Arrange
    response = { ...GROUPED, views: [{ name: "Board", kind: "kanban" }] };
    await renderBase();

    // Act
    const columns = await screen.findAllByRole("region");
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Move Tower.md to" }),
      "personaje",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Move Ana.md to" }),
      "No value",
    );

    // Assert
    expect(
      columns.map((column) => [
        column.getAttribute("aria-label"),
        within(column).getAllByRole("article").length,
      ]),
    ).toEqual([
      ["personaje", 2],
      ["lugar", 1],
      ["No value", 1],
    ]);
    await waitFor(() =>
      expect(moved).toEqual([
        {
          path: "Places/Tower.md",
          key: "tipo",
          value: { type: "text", value: "personaje" },
        },
        { path: "Characters/Ana.md", key: "tipo", value: { type: "null" } },
      ]),
    );
  });

  it("asks for a group to show a kanban board", async () => {
    // Arrange
    response = { ...TABLE, views: [{ name: "Board", kind: "kanban" }] };

    // Act
    await renderBase();

    // Assert
    expect(
      await screen.findByText(
        "Group this view by a property to see it as a board.",
      ),
    ).toBeInTheDocument();
  });

  it("edits property cells in place and leaves computed ones alone", async () => {
    // Arrange
    await renderBase();
    const table = await screen.findByRole("grid");

    // Act
    await userEvent.click(
      within(table).getAllByRole("checkbox")[1] as HTMLElement,
    );
    await userEvent.dblClick(within(table).getByText("personaje"));
    const tipo = screen.getByRole("textbox", { name: "Type" });
    await userEvent.clear(tipo);
    await userEvent.type(tipo, "lugar{Enter}");
    await userEvent.dblClick(within(table).getByText("42"));
    const edad = screen.getByRole("textbox", { name: "edad" });
    await userEvent.clear(edad);
    await userEvent.type(edad, "43{Enter}");
    await userEvent.dblClick(
      within(table).getAllByRole("button", {
        name: "Tower.md",
      })[0] as HTMLElement,
    );

    // Assert
    await waitFor(() =>
      expect(moved).toEqual([
        {
          path: "Places/Tower.md",
          key: "activo",
          value: { type: "boolean", value: true },
        },
        {
          path: "Characters/Ana.md",
          key: "tipo",
          value: { type: "text", value: "lugar" },
        },
        {
          path: "Characters/Ana.md",
          key: "note.edad",
          value: { type: "number", value: 43 },
        },
      ]),
    );
    expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
  });

  it("moves around the table with the keyboard and edits the selected cell", async () => {
    // Arrange
    await renderBase();
    const grid = await screen.findByRole("grid");
    const property = (path: string, key: string) =>
      moved.filter((edit) => edit.path === path && edit.key === key);

    // Act
    await userEvent.click(within(grid).getByText("personaje"));
    await userEvent.keyboard("{ArrowRight}7");
    await userEvent.keyboard("{Enter}");
    await userEvent.keyboard("{ArrowDown}{ArrowLeft}{Delete}{Home}");

    // Assert
    await waitFor(() =>
      expect(property("Places/Tower.md", "tipo")).toEqual([
        { path: "Places/Tower.md", key: "tipo", value: { type: "null" } },
      ]),
    );
    expect(property("Characters/Ana.md", "note.edad")).toEqual([
      {
        path: "Characters/Ana.md",
        key: "note.edad",
        value: { type: "number", value: 7 },
      },
    ]);
    expect(
      within(grid).getByRole("gridcell", { selected: true }),
    ).toHaveTextContent("Tower.md");
    expect(grid).toHaveFocus();
  });

  it("copies, cuts and pastes the selected cell", async () => {
    // Arrange
    await renderBase();
    const grid = await screen.findByRole("grid");

    // Act
    await userEvent.click(within(grid).getByText("personaje"));
    const copied = clipboard();
    fireEvent.copy(grid, { clipboardData: copied });
    await userEvent.keyboard("{ArrowDown}");
    await userEvent.paste("personaje");
    await userEvent.keyboard("{ArrowUp}{ArrowRight}");
    const cut = clipboard();
    fireEvent.cut(grid, { clipboardData: cut });

    // Assert
    expect(copied.getData("text/plain")).toBe("personaje");
    expect(cut.getData("text/plain")).toBe("42");
    await waitFor(() =>
      expect(moved).toEqual([
        {
          path: "Places/Tower.md",
          key: "tipo",
          value: { type: "text", value: "personaje" },
        },
        {
          path: "Characters/Ana.md",
          key: "note.edad",
          value: { type: "null" },
        },
      ]),
    );
  });

  it("undoes and redoes edits made in the table", async () => {
    // Arrange
    await renderBase();
    const grid = await screen.findByRole("grid");
    const activo = within(grid).getAllByRole("checkbox")[0] as HTMLElement;

    // Act
    await userEvent.click(activo.closest("td") as HTMLElement);
    await userEvent.keyboard(" ");
    await userEvent.keyboard("{Control>}z{/Control}");
    await userEvent.keyboard("{Meta>}{Shift>}z{/Shift}{/Meta}");
    await userEvent.keyboard("{Meta>}z{/Meta}{Control>}y{/Control}");

    // Assert
    await waitFor(() =>
      expect(moved.map((edit) => edit.value)).toEqual([
        { type: "boolean", value: false },
        { type: "boolean", value: true },
        { type: "boolean", value: false },
        { type: "boolean", value: true },
        { type: "boolean", value: false },
      ]),
    );
  });

  it("switches views and reloads when the vault changes", async () => {
    // Arrange
    await renderBase();
    await screen.findByRole("grid");

    // Act
    await userEvent.click(screen.getByRole("tab", { name: "Everything" }));
    await waitFor(() =>
      expect(screen.getByRole("tab", { name: "Everything" })).toHaveAttribute(
        "aria-selected",
        "true",
      ),
    );
    await emit("notes://changed", { paths: ["Characters/Ana.md"] });

    // Assert
    await waitFor(() =>
      expect(queries).toEqual([null, "Everything", "Everything"]),
    );
  });

  it("configures the current view and shows it under its new name", async () => {
    // Arrange
    await renderBase();
    await screen.findByRole("grid");
    await userEvent.click(
      screen.getByRole("button", { name: "Configure view" }),
    );
    const dialog = await screen.findByRole("dialog");

    // Act
    const name = within(dialog).getByRole("textbox", { name: "Name" });
    await userEvent.clear(name);
    await userEvent.type(name, "Cast");
    await userEvent.selectOptions(
      within(dialog).getByRole("combobox", { name: "Type" }),
      "cards",
    );
    await userEvent.click(
      within(dialog).getByRole("button", { name: "Move Type up" }),
    );
    await userEvent.selectOptions(
      await within(dialog).findByRole("combobox", { name: "Add column" }),
      "edad",
    );
    await userEvent.click(
      within(dialog).getByRole("button", { name: "Add sort" }),
    );
    await userEvent.selectOptions(
      within(dialog).getByRole("combobox", { name: "Direction" }),
      "desc",
    );
    await userEvent.click(
      within(dialog).getByRole("button", { name: "Add condition" }),
    );
    await userEvent.type(
      within(dialog).getByRole("textbox", { name: "Condition 2" }),
      "edad > 18",
    );
    await userEvent.selectOptions(
      within(dialog).getByRole("combobox", { name: "Match" }),
      "any",
    );
    await userEvent.type(
      within(dialog).getByRole("spinbutton", { name: "Result limit" }),
      "10",
    );
    await userEvent.click(within(dialog).getByRole("button", { name: "Save" }));

    // Assert
    expect(edits).toEqual([
      {
        path: "Index.base",
        view: 0,
        edit: {
          type: "configure",
          settings: {
            kind: "cards",
            name: "Cast",
            order: ["tipo", "file.name", "edad"],
            sort: [{ property: "tipo", descending: true }],
            filters: {
              type: "any",
              conditions: ['tipo == "personaje"', "edad > 18"],
            },
            groupBy: null,
            limit: 10,
          },
        },
      },
    ]);
    await waitFor(() => expect(queries).toEqual([null, "Cast"]));
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("adds, duplicates and deletes views", async () => {
    // Arrange
    await renderBase();
    await screen.findByRole("grid");

    // Act
    await userEvent.click(screen.getByRole("button", { name: "New view" }));
    await userEvent.click(
      within(await screen.findByRole("dialog")).getByRole("button", {
        name: "Save",
      }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: "Configure view" }),
    );
    await userEvent.click(
      within(await screen.findByRole("dialog")).getByRole("button", {
        name: "Duplicate",
      }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: "Configure view" }),
    );
    await userEvent.click(
      within(await screen.findByRole("dialog")).getByRole("button", {
        name: "Delete view",
      }),
    );

    // Assert
    expect(edits.map((item) => item.edit)).toEqual([
      {
        type: "add",
        settings: {
          kind: "table",
          name: "New view",
          order: ["file.name", "tipo"],
          sort: [],
          filters: { type: "none" },
          groupBy: null,
          limit: null,
        },
      },
      { type: "duplicate", name: "Characters (copy)" },
      { type: "delete" },
    ]);
    await waitFor(() =>
      expect(queries).toEqual([
        null,
        "New view",
        "Characters (copy)",
        "Everything",
      ]),
    );
  });

  it("adds a note from the current view and opens it", async () => {
    // Arrange
    await renderBase();
    await screen.findByRole("grid");

    // Act
    await userEvent.click(screen.getByRole("button", { name: "New note" }));
    await userEvent.type(
      within(await screen.findByRole("dialog")).getByRole("textbox"),
      "Plan{Enter}",
    );

    // Assert
    expect(edits).toEqual([
      { base: "Index.base", view: "Characters", title: "Plan" },
    ]);
    await waitFor(() =>
      expect(useVault.getState().selected).toBe("Characters/Plan.md"),
    );
  });

  it("leaves nested filters to the base file", async () => {
    // Arrange
    response = {
      ...TABLE,
      settings: { ...TABLE.settings, filters: { type: "complex" } },
    };
    await renderBase();
    await screen.findByRole("grid");

    // Act
    await userEvent.click(
      screen.getByRole("button", { name: "Configure view" }),
    );

    // Assert
    expect(
      await within(await screen.findByRole("dialog")).findByText(
        "This view's filters are nested; edit them in the .base file.",
      ),
    ).toBeInTheDocument();
  });

  it("explains why a base cannot be shown", async () => {
    // Arrange
    failing = true;

    // Act
    await renderBase();

    // Assert
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "This base is not valid: views",
    );
  });

  it("orders cells of every type with empty values last", () => {
    // Arrange
    const cells = [
      { type: "null" },
      { type: "number", value: 10 },
      { type: "number", value: 9 },
      { type: "text", value: "b" },
      { type: "list", items: [] },
      { type: "link", target: "a", label: null },
      { type: "file", path: "c" },
      { type: "boolean", value: true },
      { type: "date", milliseconds: 5 },
      { type: "list", items: [{ type: "text", value: "a2" }] },
    ] satisfies CellView[];

    // Act
    const sorted = [...(cells as CellView[])]
      .sort(compareCells)
      .map((cell) => cell.type);

    // Assert
    expect(sorted.slice(0, 3)).toEqual(["boolean", "date", "number"]);
    expect(sorted.slice(-2)).toEqual(["null", "list"]);
    expect(compareCells(undefined, { type: "null" })).toBe(0);
  });

  async function renderBase() {
    const i18n = await createI18n("en");
    useVault.setState({
      vault: { path: "/vaults/work", name: "work" },
      selected: "Index.base",
    });
    render(
      <I18nextProvider i18n={i18n}>
        <BaseView path="Index.base" />
      </I18nextProvider>,
    );
  }

  function clipboard() {
    const data = new Map<string, string>();
    return {
      setData: (type: string, value: string) => data.set(type, value),
      getData: (type: string) => data.get(type) ?? "",
    };
  }

  function firstColumn() {
    return screen
      .getAllByRole("row")
      .filter((row) => row.closest("tfoot") === null)
      .flatMap((row) =>
        within(row)
          .queryAllByRole("gridcell")
          .slice(0, 1)
          .map((cell) => cell.textContent),
      );
  }
});
