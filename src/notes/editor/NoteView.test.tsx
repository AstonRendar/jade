import { EditorView } from "@codemirror/view";
import { useEditorCommands } from "../store/editorCommandStore";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { useEditor } from "../store/editorStore";
import { useEditorSettings } from "../store/editorSettingsStore";
import { usePropertiesDisplay } from "../store/propertiesDisplayStore";
import { useReveal } from "../store/revealStore";
import { useSearch } from "../store/searchStore";
import { useVault } from "../store/vaultStore";
import type { NotePropertiesView } from "../../shared/bindings/NotePropertiesView";
import type { PropertySummaryView } from "../../shared/bindings/PropertySummaryView";
import type { PropertyView } from "../../shared/bindings/PropertyView";
import { NoteView } from "./NoteView";
import { followLink } from "../ui/followLink";

const HEAD = "---\ntipo: personaje\n---\n";
const NOTES: Record<string, string> = {
  "ideas.md": "# Ideas\n\nSee [[Plan]].",
  "ana.md": `${HEAD}Ana's story`,
  "broken.md": "---\n: [\n---\nbody",
  "tasks.md": `${HEAD}- [ ] Write\n- [x] Publish`,
  "tags.md": "Idea #saga/norte and `#code`",
  "sections.md": "# One\nfirst\n# Two\nsecond",
  "embeds.md": "Antes\n\n![[Viaje#Día 2]]\n",
  "plan (conflict 2026-12-07 1030).md": "Plan\nremoto",
  "viaje.md": "# Viaje\n## Día 1\nLlegada\n## Día 2\nExcursión a Ostia\n",
};
const PROPERTIES: PropertyView[] = [
  { key: "tipo", value: { type: "text", value: "personaje" } },
  {
    key: "tags",
    value: { type: "list", items: [{ type: "text", value: "saga" }] },
  },
  { key: "edad", value: { type: "number", value: 42 } },
  { key: "activo", value: { type: "boolean", value: true } },
  { key: "nacido", value: { type: "text", value: "1024-03-04" } },
  { key: "mentor", value: { type: "text", value: "[[Bruno|El maestro]]" } },
  {
    key: "datos",
    value: {
      type: "map",
      entries: [{ key: "nivel", value: { type: "number", value: 3 } }],
    },
  },
  { key: "vacío", value: { type: "null" } },
];
const CATALOG: PropertySummaryView[] = [
  { name: "tipo", kind: "text", count: 2, values: ["lugar", "personaje"] },
  { name: "tags", kind: "tags", count: 1, values: ["saga"] },
  { name: "nacido", kind: "date", count: 1, values: [] },
  { name: "edad", kind: "number", count: 1, values: [] },
  { name: "aliases", kind: "aliases", count: 1, values: [] },
];

function bodyOf(content: string): string {
  return content.startsWith("---\n")
    ? content.slice(content.indexOf("---\n", 4) + 4)
    : content;
}

function readProperties(content: string): NotePropertiesView {
  if (content.startsWith("---\n: [")) {
    return { properties: [], bodyStart: 0, valid: false };
  }
  if (!content.startsWith("---\n")) {
    return { properties: [], bodyStart: 0, valid: true };
  }
  return {
    properties: content.startsWith(HEAD) ? PROPERTIES : [],
    bodyStart: content.length - bodyOf(content).length,
    valid: true,
  };
}

describe("NoteView", () => {
  let followed: string[];
  let written: PropertyView[][];
  let typed: Record<string, unknown>[];
  let insertions: Record<string, unknown>[];
  let created: Record<string, unknown>[];
  let saved: Record<string, unknown>[];

  beforeEach(() => {
    resetStores();
    followed = [];
    written = [];
    typed = [];
    insertions = [];
    created = [];
    saved = [];
    mockIPC(
      (command, args) => {
        const values = (args ?? {}) as Record<string, unknown>;
        if (command === "notes_read_note") {
          return NOTES[values.path as string] ?? "plan";
        }
        if (command === "notes_read_properties") {
          return readProperties(values.content as string);
        }
        if (command === "notes_write_properties") {
          written.push(values.properties as PropertyView[]);
          return `${HEAD}${bodyOf(values.content as string)}`;
        }
        if (command === "notes_list_properties") {
          return CATALOG;
        }
        if (command === "notes_list_tags") {
          return [{ name: "saga", count: 1 }];
        }
        if (command === "notes_set_property_type") {
          typed.push(values);
          return null;
        }
        if (command === "notes_follow_link") {
          followed.push(values.target as string);
          return { path: "plan.md", created: false };
        }
        if (command === "notes_list_entries") {
          return [];
        }
        if (command === "notes_create_note") {
          created.push(values);
          return `${values.title as string}.md`;
        }
        if (command === "notes_write_link") {
          return `[${values.target as string}](${values.target as string})`;
        }
        if (command === "notes_save_note") {
          saved.push(values);
          return null;
        }
        if (command === "notes_resolve_links") {
          return (values.targets as string[]).map((target) => ({
            target,
            path: target === "Plan" ? "plan.md" : `${target.toLowerCase()}.md`,
          }));
        }
        if (command === "notes_list_templates") {
          return ["Plantillas/Reunión.md", "Plantillas/Libro.md"];
        }
        if (command === "notes_insert_template") {
          const insertion = values.insertion as Record<string, unknown>;
          insertions.push(insertion);
          return {
            content: `Reunión\n${insertion.content as string}`,
            cursor: 8,
          };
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

  it("shows the note title and rendered content in preview", async () => {
    // Arrange
    await renderNote("ideas.md");

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));

    // Assert
    expect(
      screen.getByRole("heading", { level: 1, name: "ideas" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { level: 1, name: "Ideas" }),
    ).toBeInTheDocument();
  });

  it("searches a tag clicked in the preview", async () => {
    // Arrange
    await renderNote("tags.md");
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));

    // Act
    await userEvent.click(screen.getByText("#saga/norte"));

    // Assert
    expect(useSearch.getState()).toMatchObject({
      open: true,
      query: "#saga/norte",
    });
  });

  it("follows a wikilink from the preview", async () => {
    // Arrange
    await renderNote("ideas.md");
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));

    // Act
    await userEvent.click(screen.getByRole("link", { name: "Plan" }));

    // Assert
    await waitFor(() => expect(useVault.getState().selected).toBe("plan.md"));
    expect(followed).toEqual(["Plan"]);
  });

  it("previews a linked note while hovering it with the modifier key", async () => {
    // Arrange
    await renderNote("ideas.md");
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));
    const link = screen.getByRole("link", { name: "Plan" });

    // Act
    fireEvent.mouseOver(link, { ctrlKey: true });
    const popover = await screen.findByRole("dialog", { name: "plan.md" });
    fireEvent.keyDown(window, { key: "Escape" });

    // Assert
    expect(popover).toHaveTextContent("plan");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("extracts the selection to a new note and links it", async () => {
    // Arrange
    await renderNote("ideas.md");
    const content = document.querySelector(".cm-content") as HTMLElement;
    await waitFor(() => expect(content.textContent).toContain("See"));
    const view = EditorView.findFromDOM(content);
    view?.dispatch({ selection: { anchor: 9, head: 12 } });

    // Act
    useEditorCommands.getState().request("extract");
    await userEvent.type(
      await screen.findByRole("textbox", {
        name: "Extract current selection…",
      }),
      "Visto{Enter}",
    );

    // Assert
    await waitFor(() =>
      expect(useEditor.getState().draft).toBe(
        "# Ideas\n\n[Visto.md](Visto.md) [[Plan]].",
      ),
    );
    expect(created).toEqual([
      { folder: null, title: "Visto", from: "ideas.md" },
    ]);
    expect(saved).toContainEqual({ path: "Visto.md", content: "See" });
  });

  it("embeds the section of another note in the preview", async () => {
    // Arrange
    await renderNote("embeds.md");

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));

    // Assert
    expect(await screen.findByText(/Excursión a Ostia/)).toBeInTheDocument();
    expect(screen.queryByText("Llegada")).not.toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Viaje › Día 2" }),
    ).toBeInTheDocument();
  });

  it("follows a link to a heading and reveals it", async () => {
    // Arrange
    await renderNote("sections.md");

    // Act
    followLink("#Two");

    // Assert
    await waitFor(() =>
      expect(useReveal.getState().request).toMatchObject({
        line: 3,
        heading: 1,
      }),
    );
    expect(useReveal.getState().pending).toBeNull();
  });

  it("checks tasks from the editor, its shortcut and the preview", async () => {
    // Arrange
    await renderNote("tasks.md");
    const boxes = () =>
      Array.from(document.querySelectorAll<HTMLInputElement>("input.cm-task"));
    await waitFor(() => expect(boxes()).toHaveLength(2));
    const shown = boxes().map((box) => box.checked);

    // Act
    fireEvent.mouseDown(boxes()[0] as HTMLElement);
    const clicked = useEditor.getState().draft;
    (document.querySelector(".cm-content") as HTMLElement).focus();
    await userEvent.keyboard("{Control>}l{/Control}");
    const toggled = useEditor.getState().draft;
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));
    await userEvent.click(
      document.querySelectorAll<HTMLInputElement>(
        "input.task",
      )[1] as HTMLElement,
    );

    // Assert
    expect(shown).toEqual([false, true]);
    expect(clicked).toBe(`${HEAD}- [x] Write\n- [x] Publish`);
    expect(toggled).toBe(`${HEAD}- [ ] Write\n- [x] Publish`);
    expect(useEditor.getState().draft).toBe(
      `${HEAD}- [ ] Write\n- [ ] Publish`,
    );
  });

  it("highlights tags in the editor outside code", async () => {
    // Arrange
    await renderNote("tags.md");

    // Act
    const highlighted = await waitFor(() => {
      const found = Array.from(document.querySelectorAll(".cm-tag"));
      expect(found).not.toHaveLength(0);
      return found.map((tag) => tag.textContent);
    });

    // Assert
    expect(highlighted).toEqual(["#saga/norte"]);
  });

  it("folds sections from the gutter and remembers them for the note", async () => {
    // Arrange
    localStorage.clear();
    await renderNote("sections.md");
    const markers = () =>
      Array.from(
        document.querySelectorAll<HTMLElement>(
          '.cm-gutterElement:not([style*="hidden"]) .cm-fold-marker',
        ),
      );
    await waitFor(() => expect(markers()).toHaveLength(2));

    // Act
    fireEvent.click(markers()[0] as HTMLElement);
    const stored = localStorage.getItem("jade:folds:/vaults/work:sections.md");
    cleanup();
    await renderNote("sections.md");

    // Assert
    expect(stored).toBe("[1]");
    await waitFor(() =>
      expect(document.querySelector(".cm-foldPlaceholder")).not.toBeNull(),
    );
    expect(document.querySelector(".cm-content")).not.toHaveTextContent(
      "first",
    );
    expect(document.querySelector(".cm-content")).toHaveTextContent("second");
  });

  it("opens notes in the editor by default", async () => {
    // Arrange
    await renderNote("ideas.md");

    // Act
    const editing = screen.getByRole("button", { name: "Edit" });

    // Assert
    expect(editing).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByRole("textbox")).toBeInTheDocument();
  });

  it("shows the properties as fields when reading and the body alone", async () => {
    // Arrange
    await renderNote("ana.md");

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));

    // Assert
    const panel = screen.getByRole("region", { name: "Properties" });
    expect(panel).toHaveTextContent("personaje");
    expect(panel).toHaveTextContent("saga");
    expect(panel).toHaveTextContent("42");
    expect(panel).toHaveTextContent("nivel: 3");
    expect(screen.getByRole("checkbox")).toBeChecked();
    expect(screen.queryByText(/tipo: personaje/)).not.toBeInTheDocument();
    expect(screen.getByText("Ana's story")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "El maestro" }));
    expect(followed).toEqual(["Bruno"]);
  });

  it("edits the body without touching the properties block", async () => {
    // Arrange
    await renderNote("ana.md");

    // Act
    const editor = document.querySelector(".cm-content") as HTMLElement;
    const shown = editor.textContent;

    // Assert
    expect(shown).toBe("Ana's story");
    expect(screen.getByRole("combobox", { name: "tipo" })).toHaveValue(
      "personaje",
    );
  });

  it("hides the properties when the vault says so", async () => {
    // Arrange
    usePropertiesDisplay.setState({ display: "hidden" });
    await renderNote("ana.md");

    // Act
    const shownWhileEditing =
      document.querySelector(".cm-content")?.textContent;
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));

    // Assert
    expect(shownWhileEditing).toBe("Ana's story");
    expect(screen.queryByRole("region", { name: "Properties" })).toBeNull();
    expect(screen.getByText("Ana's story")).toBeInTheDocument();
  });

  it("edits the properties as YAML in source mode and shows them as fields when reading", async () => {
    // Arrange
    usePropertiesDisplay.setState({ display: "source" });
    await renderNote("ana.md");

    // Act
    const editor = document.querySelector(".cm-content") as HTMLElement;
    const shownWhileEditing = editor.textContent;
    const panelWhileEditing = screen.queryByRole("region", {
      name: "Properties",
    });
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));

    // Assert
    expect(shownWhileEditing).toContain("tipo: personaje");
    expect(shownWhileEditing).toContain("Ana's story");
    expect(panelWhileEditing).toBeNull();
    expect(
      screen.getByRole("region", { name: "Properties" }),
    ).toHaveTextContent("personaje");
  });

  it("writes changed, added and removed properties back into the note", async () => {
    // Arrange
    await renderNote("ana.md");
    const tipo = screen.getByRole("combobox", { name: "tipo" });

    // Act
    await userEvent.clear(tipo);
    await userEvent.type(tipo, "lugar{Enter}");
    await userEvent.click(screen.getByRole("checkbox", { name: "activo" }));
    await userEvent.click(screen.getByRole("button", { name: "Remove saga" }));
    await userEvent.type(
      screen.getByRole("combobox", { name: "Add a value to tags" }),
      "norte{Enter}",
    );
    await userEvent.click(screen.getByRole("button", { name: "Remove vacío" }));
    await userEvent.click(screen.getByRole("button", { name: /Add property/ }));
    await userEvent.type(
      screen.getByRole("combobox", { name: "Property name" }),
      "aliases{Enter}",
    );

    // Assert
    await waitFor(() => expect(written).toHaveLength(6));
    expect(written[0]?.[0]).toEqual({
      key: "tipo",
      value: { type: "text", value: "lugar" },
    });
    expect(written[1]?.[3]).toEqual({
      key: "activo",
      value: { type: "boolean", value: false },
    });
    expect(written[2]?.[1]?.value).toEqual({ type: "list", items: [] });
    expect(written[3]?.[1]?.value).toEqual({
      type: "list",
      items: [
        { type: "text", value: "saga" },
        { type: "text", value: "norte" },
      ],
    });
    expect(written[4]?.map((property) => property.key)).not.toContain("vacío");
    expect(written[5]?.at(-1)).toEqual({
      key: "aliases",
      value: { type: "list", items: [] },
    });
    expect(useEditor.getState().draft).toBe(`${HEAD}Ana's story`);
  });

  it("renames properties and converts numbers", async () => {
    // Arrange
    await renderNote("ana.md");

    // Act
    const name = screen.getAllByRole("textbox", {
      name: "Property name",
    })[0] as HTMLElement;
    await userEvent.clear(name);
    await userEvent.type(name, "clase{Enter}");
    const age = screen.getByRole("spinbutton", { name: "edad" });
    await userEvent.clear(age);
    await userEvent.type(age, "43{Enter}");
    const born = screen.getByLabelText("nacido");
    await userEvent.clear(born);

    // Assert
    await waitFor(() => expect(written).toHaveLength(3));
    expect(written[0]?.[0]?.key).toBe("clase");
    expect(written[1]?.[2]).toEqual({
      key: "edad",
      value: { type: "number", value: 43 },
    });
    expect(written[2]?.[4]).toEqual({ key: "nacido", value: { type: "null" } });
  });

  it("changes the type of a property for the whole vault from its icon", async () => {
    // Arrange
    await renderNote("ana.md");

    // Act
    await userEvent.click(
      screen.getByRole("button", { name: "Type of tipo: Text" }),
    );
    await userEvent.click(screen.getByRole("menuitemradio", { name: "List" }));
    await userEvent.click(
      screen.getByRole("button", { name: "Type of nacido: Date" }),
    );
    await userEvent.click(
      screen.getByRole("menuitemradio", { name: "Date & time" }),
    );

    // Assert
    expect(typed).toEqual([
      { name: "tipo", kind: "multitext" },
      { name: "nacido", kind: "datetime" },
    ]);
    expect(
      screen.queryByRole("button", { name: /^Type of tags/ }),
    ).not.toBeInTheDocument();
  });

  it("warns about a malformed properties block and keeps it as text", async () => {
    // Arrange
    await renderNote("broken.md");

    // Act
    const alert = screen.getByRole("alert");

    // Assert
    expect(alert).toHaveTextContent("not valid YAML");
    expect(document.querySelector(".cm-content")?.textContent).toContain(": [");
  });

  it("inserts a template at the cursor and places the cursor after it", async () => {
    // Arrange
    await renderNote("ideas.md");

    // Act
    await userEvent.click(
      screen.getByRole("button", { name: "Insert template" }),
    );
    await userEvent.type(
      screen.getByRole("combobox", { name: "Insert template" }),
      "reu",
    );
    const offered = screen
      .getAllByRole("option")
      .map((option) => option.textContent);
    await userEvent.click(screen.getByRole("option", { name: /Reunión/ }));

    // Assert
    expect(offered).toEqual(["ReuniónPlantillas/Reunión.md"]);
    await waitFor(() =>
      expect(useEditor.getState().draft).toBe(
        "Reunión\n# Ideas\n\nSee [[Plan]].",
      ),
    );
    expect(insertions).toEqual([
      expect.objectContaining({
        template: "Plantillas/Reunión.md",
        note: "ideas.md",
        content: "# Ideas\n\nSee [[Plan]].",
        at: 0,
      }),
    ]);
    expect(useReveal.getState().request).toMatchObject({ offset: 8 });
    expect(document.querySelector(".cm-content")?.textContent).toContain(
      "Reunión",
    );
  });

  it("offers to merge a conflict copy into its note", async () => {
    // Arrange
    useVault.setState({
      entries: [
        { path: "plan.md", kind: "note" },
        { path: "plan (conflict 2026-12-07 1030).md", kind: "note" },
      ],
    });
    await renderNote("plan (conflict 2026-12-07 1030).md");

    // Act
    await userEvent.click(
      screen.getByRole("button", { name: "Compare and merge" }),
    );

    // Assert
    expect(screen.getByRole("status")).toHaveTextContent(
      "Conflict copy of “plan”.",
    );
    expect(
      await screen.findByRole("dialog", { name: "Merge conflict copy" }),
    ).toBeInTheDocument();
  });

  it("follows the spellcheck and Vim settings of the vault", async () => {
    // Arrange
    await renderNote("ideas.md");
    const content = document.querySelector(".cm-content") as HTMLElement;

    // Act
    useEditorSettings.setState({ spellcheck: false, vimMode: true });

    // Assert
    await waitFor(() =>
      expect(document.querySelector(".cm-vimMode")).not.toBeNull(),
    );
    expect(content).toHaveAttribute("spellcheck", "false");
  });

  it("hides the syntax of the lines not being edited until live preview is off", async () => {
    // Arrange
    await renderNote("ideas.md");
    const content = document.querySelector(".cm-content") as HTMLElement;
    const livePreview = content.textContent;

    // Act
    useEditorSettings.setState({ livePreview: false });

    // Assert
    expect(livePreview).toContain("# Ideas");
    expect(livePreview).toContain("See Plan.");
    await waitFor(() => expect(content).toHaveTextContent("See [[Plan]]."));
  });

  async function renderNote(path: string) {
    const i18n = await createI18n("en");
    useVault.setState({
      vault: { path: "/vaults/work", name: "work" },
      selected: path,
    });
    await useEditor.getState().load(path);
    render(
      <I18nextProvider i18n={i18n}>
        <NoteView />
      </I18nextProvider>,
    );
    await waitFor(() =>
      expect(document.querySelector(".cm-content")).not.toBeNull(),
    );
  }
});
