import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { useTreeReveal } from "../notes/store/treeRevealStore";
import { usePlatform } from "./platformStore";
import { useEditor } from "../notes/store/editorStore";
import { useVault } from "../notes/store/vaultStore";
import type { PreferencesView } from "../shared/bindings/PreferencesView";
import type { RepositoryStatusView } from "../shared/bindings/RepositoryStatusView";
import { createI18n } from "../shared/i18n";
import { useFilesAndLinks } from "../notes/store/filesAndLinksStore";
import { resetStores } from "../shared/testing/resetStores";
import { Workspace } from "./Workspace";

type Call = { command: string; args: Record<string, unknown> };

describe("navigation, history, sync and settings", () => {
  let calls: Call[];
  let searchHits: { path: string; line: number; text: string }[];
  let preferences: PreferencesView;
  let status: RepositoryStatusView;
  let pinned: string[];

  beforeEach(() => {
    resetStores();
    calls = [];
    pinned = ["global-search:open"];
    searchHits = [{ path: "ideas.md", line: 1, text: "Notes about jade" }];
    preferences = {
      locale: "en",
      theme: "system",
      autoSyncMinutes: 5,
      recentVaults: ["/vaults/work"],
      recentCommands: [],
    };
    status = {
      isRepository: true,
      branch: "main",
      remote: "https://git.example.com/work.git",
      pendingChanges: 2,
      ahead: 0,
      behind: 0,
    };
    mockIPC(
      (command, args) => {
        const values = (args ?? {}) as Record<string, unknown>;
        calls.push({ command, args: values });
        return respond(command, values);
      },
      { shouldMockEvents: true },
    );
  });

  afterEach(async () => {
    cleanup();
    await new Promise((resolve) => setTimeout(resolve, 0));
    clearMocks();
  });

  it("opens a note from the quick switcher", async () => {
    // Arrange
    await openVault();

    // Act
    await userEvent.keyboard("{Control>}o{/Control}");
    await userEvent.type(screen.getByRole("combobox"), "pla{Enter}");

    // Assert
    await waitFor(() =>
      expect(useVault.getState().selected).toBe("projects/plan.md"),
    );
  });

  it("runs commands from the palette, pinned first and then recent", async () => {
    // Arrange
    preferences = { ...preferences, recentCommands: ["jade:sync"] };
    await openVault();

    // Act
    await userEvent.keyboard("{Control>}p{/Control}");
    const order = screen
      .getAllByRole("option")
      .slice(0, 3)
      .map((option) => option.firstChild?.textContent);
    await userEvent.type(screen.getByRole("combobox"), "settin{Enter}");

    // Assert
    expect(order).toEqual(["Search in all files", "Sync now", "Choose branch"]);
    expect(
      await screen.findByRole("dialog", { name: "Settings" }),
    ).toBeInTheDocument();
    await waitFor(() =>
      expect(called("preferences_remember_command")).toEqual([
        { id: "app:open-settings" },
      ]),
    );
  });

  it("opens a random note from the palette", async () => {
    // Arrange
    await openVault();

    // Act
    await userEvent.keyboard("{Control>}p{/Control}");
    await userEvent.type(screen.getByRole("combobox"), "random note{Enter}");

    // Assert
    await waitFor(() =>
      expect(["ideas.md", "projects/plan.md"]).toContain(
        useVault.getState().selected,
      ),
    );
  });

  it("merges the open note into another one from the palette", async () => {
    // Arrange
    await openNote("projects/plan.md");

    // Act
    await userEvent.keyboard("{Control>}p{/Control}");
    await userEvent.type(screen.getByRole("combobox"), "merge current{Enter}");
    await userEvent.type(screen.getByRole("combobox"), "ideas{Enter}");

    // Assert
    await waitFor(() =>
      expect(called("notes_merge_note")).toEqual([
        { source: "projects/plan.md", target: "ideas.md" },
      ]),
    );
    await waitFor(() => expect(useVault.getState().selected).toBe("ideas.md"));
  });

  it("pins and unpins commands in the vault's palette settings", async () => {
    // Arrange
    await openVault();

    // Act
    await userEvent.click(
      screen.getByRole("button", { name: "Command palette" }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: "Pin: Sync now" }),
    );
    await userEvent.click(
      await screen.findByRole("button", {
        name: "Unpin: Search in all files",
      }),
    );

    // Assert
    await waitFor(() =>
      expect(called("notes_set_pinned_commands")).toEqual([
        { ids: ["global-search:open", "jade:sync"] },
        { ids: ["jade:sync"] },
      ]),
    );
    expect(
      screen.getByRole("button", { name: "Unpin: Sync now" }),
    ).toHaveAttribute("aria-pressed", "true");
  });

  it("runs editor commands on the open note from the palette", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("treeitem", { name: "ideas" }));
    await screen.findByRole("heading", { level: 1, name: "ideas" });

    // Act
    await userEvent.keyboard("{Control>}p{/Control}");
    await userEvent.type(screen.getByRole("combobox"), "insert templ{Enter}");

    // Assert
    expect(
      await screen.findByRole("dialog", { name: "Insert template" }),
    ).toBeInTheDocument();
  });

  it("exports the open note to PDF from the palette where printing works", async () => {
    // Arrange
    await openVault();
    usePlatform.setState({
      capabilities: {
        canOpenFolders: true,
        canPrint: true,
        canOpenWindows: true,
        managedVaultsFolder: null,
      },
    });
    await userEvent.click(screen.getByRole("treeitem", { name: "ideas" }));
    await screen.findByRole("heading", { level: 1, name: "ideas" });

    // Act
    await userEvent.keyboard("{Control>}p{/Control}");
    await userEvent.type(screen.getByRole("combobox"), "export to pdf{Enter}");
    await userEvent.click(
      await screen.findByRole("button", { name: "Export" }),
    );

    // Assert
    expect(called("app_print")).toHaveLength(1);
  });

  it("opens a note from the graph view", async () => {
    // Arrange
    await openVault();

    // Act
    await userEvent.keyboard("{Control>}p{/Control}");
    await userEvent.type(screen.getByRole("combobox"), "graph view{Enter}");
    const graph = await screen.findByRole("dialog", { name: "Graph view" });
    await userEvent.click(
      await within(graph).findByRole("button", { name: "plan" }),
    );

    // Assert
    expect(useVault.getState().selected).toBe("projects/plan.md");
    expect(screen.queryByRole("dialog", { name: "Graph view" })).toBeNull();
  });

  it("inserts a table into the open note from the palette", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("treeitem", { name: "ideas" }));
    await screen.findByRole("heading", { level: 1, name: "ideas" });

    // Act
    await userEvent.keyboard("{Control>}p{/Control}");
    await userEvent.type(screen.getByRole("combobox"), "insert table{Enter}");

    // Assert
    await waitFor(() =>
      expect(useEditor.getState().draft).toContain(
        "|     |     |\n| --- | --- |\n|     |     |",
      ),
    );
  });

  it("finds and replaces in the open note from the palette", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("treeitem", { name: "ideas" }));
    await screen.findByRole("heading", { level: 1, name: "ideas" });
    await userEvent.click(screen.getByRole("button", { name: "Preview" }));

    // Act
    await userEvent.keyboard("{Control>}p{/Control}");
    await userEvent.type(screen.getByRole("combobox"), "find and rep{Enter}");

    // Assert
    expect(
      await screen.findByRole("textbox", { name: "Replace" }),
    ).toHaveFocus();
    expect(screen.getByRole("textbox", { name: "Find" })).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Replace all" }),
    ).toBeInTheDocument();
  });

  it("reveals a file in the tree, opening its folders", async () => {
    // Arrange
    await openVault();

    // Act
    act(() => useTreeReveal.getState().reveal("projects/plan.md"));

    // Assert
    const plan = await screen.findByRole("treeitem", { name: "plan" });
    expect(plan).toHaveFocus();
    expect(screen.getByRole("treeitem", { name: "projects" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
  });

  it("opens a base from the tree as a table and a note from the base", async () => {
    // Arrange
    await openVault();

    // Act
    await userEvent.click(screen.getByRole("treeitem", { name: "Index.base" }));
    await userEvent.click(
      await screen.findByRole("button", { name: "ideas.md" }),
    );

    // Assert
    expect(called("notes_read_note")).toEqual([{ path: "ideas.md" }]);
    await screen.findByRole("heading", { level: 1, name: "ideas" });
  });

  it("keeps several notes open in tabs", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("treeitem", { name: "ideas" }));

    // Act
    await userEvent.click(screen.getByRole("treeitem", { name: "projects" }));
    fireEvent.click(await screen.findByRole("treeitem", { name: "plan" }), {
      metaKey: true,
    });

    // Assert
    const tabs = within(screen.getByRole("tablist", { name: "Open notes" }))
      .getAllByRole("tab")
      .map((tab) => tab.textContent);
    expect(tabs).toEqual(["ideas", "plan"]);
    expect(screen.getByRole("tab", { name: "plan" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await screen.findByRole("heading", { level: 1, name: "plan" });
  });

  it("switches, cycles and closes tabs", async () => {
    // Arrange
    await openVault();
    useVault.getState().select("ideas.md");
    useVault.getState().openInNewTab("projects/plan.md");
    await screen.findByRole("tab", { name: "plan" });

    // Act
    await userEvent.click(screen.getByRole("tab", { name: "ideas" }));
    const clicked = useVault.getState().selected;
    await userEvent.keyboard("{Control>}{Tab}{/Control}");
    const cycled = useVault.getState().selected;
    await userEvent.click(screen.getByRole("button", { name: "Close plan" }));
    await userEvent.keyboard("{Control>}w{/Control}");

    // Assert
    expect(clicked).toBe("ideas.md");
    expect(cycled).toBe("projects/plan.md");
    expect(
      screen.queryByRole("tablist", { name: "Open notes" }),
    ).not.toBeInTheDocument();
    expect(useVault.getState().selected).toBeNull();
  });

  it("closes other tabs from a tab's menu and reorders tabs by dragging", async () => {
    // Arrange
    await openVault();
    useVault.getState().select("ideas.md");
    useVault.getState().openInNewTab("projects/plan.md");
    useVault.getState().openInNewTab("ideas.md");
    const plan = await screen.findByRole("tab", { name: "plan" });

    // Act
    const dragged = plan.closest("[draggable]") as HTMLElement;
    fireEvent.dragStart(dragged);
    fireEvent.drop(
      screen
        .getByRole("tab", { name: "ideas" })
        .closest("[draggable]") as HTMLElement,
    );
    const reordered = useVault.getState().tabs;
    fireEvent.contextMenu(screen.getByRole("tab", { name: "ideas" }));
    await userEvent.click(
      screen.getByRole("menuitem", { name: "Close other tabs" }),
    );

    // Assert
    expect(reordered).toEqual(["projects/plan.md", "ideas.md"]);
    expect(useVault.getState().tabs).toEqual(["ideas.md"]);
  });

  it("splits a tab into a new pane and works on the pane clicked", async () => {
    // Arrange
    await openVault();
    useVault.getState().select("ideas.md");
    useVault.getState().openInNewTab("projects/plan.md");
    fireEvent.contextMenu(await screen.findByRole("tab", { name: "plan" }));

    // Act
    await userEvent.click(
      screen.getByRole("menuitem", { name: "Split right" }),
    );
    const [first, second] = await waitFor(() => {
      const panes = screen.getAllByRole("region", { name: "Pane" });
      expect(panes).toHaveLength(2);
      return panes;
    });
    await within(second as HTMLElement).findByText("current content");
    fireEvent.pointerDown(first as HTMLElement);

    // Assert
    expect(
      within(first as HTMLElement).getByRole("tab", { name: "ideas" }),
    ).toBeInTheDocument();
    expect(useVault.getState().activePane).toBe(
      useVault.getState().panes[0]?.id,
    );
    expect(
      within(second as HTMLElement).getByRole("tab", { name: "plan" }),
    ).toHaveAttribute("aria-selected", "true");
  });

  it("drags a tab to another pane and stacks a pane's tabs", async () => {
    // Arrange
    await openVault();
    useVault.getState().select("ideas.md");
    useVault.getState().split("row", "projects/plan.md");
    const [first, second] = await waitFor(() => {
      const panes = screen.getAllByRole("region", { name: "Pane" });
      expect(panes).toHaveLength(2);
      return panes as HTMLElement[];
    });

    // Act
    fireEvent.dragStart(
      within(second as HTMLElement)
        .getByRole("tab", { name: "plan" })
        .closest("[draggable]") as HTMLElement,
    );
    fireEvent.drop(within(first as HTMLElement).getByRole("tablist"));
    await waitFor(() =>
      expect(screen.getAllByRole("region", { name: "Pane" })).toHaveLength(1),
    );
    fireEvent.contextMenu(screen.getByRole("tab", { name: "ideas" }));
    await userEvent.click(screen.getByRole("menuitem", { name: "Stack tabs" }));

    // Assert
    expect(useVault.getState().tabs).toEqual(["ideas.md", "projects/plan.md"]);
    expect(
      await screen.findByRole("heading", { level: 2, name: "ideas" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { level: 2, name: "plan" }),
    ).toBeInTheDocument();
    await screen.findByText("Notes about jade");
  });

  it("opens a note in a new tab from its context menu", async () => {
    // Arrange
    await openVault();
    useVault.getState().select("ideas.md");
    await userEvent.click(screen.getByRole("treeitem", { name: "projects" }));

    // Act
    fireEvent.contextMenu(
      await screen.findByRole("treeitem", { name: "plan" }),
    );
    await userEvent.click(
      screen.getByRole("menuitem", { name: "Open in new tab" }),
    );

    // Assert
    expect(useVault.getState().tabs).toEqual(["ideas.md", "projects/plan.md"]);
  });

  it("finds text in every note and opens a hit", async () => {
    // Arrange
    await openVault();

    // Act
    await userEvent.keyboard("{Control>}{Shift>}f{/Shift}{/Control}");
    await userEvent.type(
      screen.getByRole("searchbox", { name: "Search files and text…" }),
      "jade",
    );
    await userEvent.click(
      await screen.findByRole("button", { name: /Notes about jade/ }),
    );

    // Assert
    await waitFor(() => expect(useVault.getState().selected).toBe("ideas.md"));
    expect(called("notes_search")).toContainEqual({
      query: "jade",
      order: "fileName",
    });
  });

  it("searches again in the chosen order", async () => {
    // Arrange
    await openVault();
    await userEvent.keyboard("{Control>}{Shift>}f{/Shift}{/Control}");
    await userEvent.type(
      screen.getByRole("searchbox", { name: "Search files and text…" }),
      "jade",
    );
    await screen.findByRole("button", { name: /Notes about jade/ });

    // Act
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Sort results" }),
      "modifiedNewest",
    );

    // Assert
    await waitFor(() =>
      expect(called("notes_search")).toContainEqual({
        query: "jade",
        order: "modifiedNewest",
      }),
    );
  });

  it("finds files by name and opens them, also in a new tab", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("button", { name: "Search" }));
    const box = screen.getByRole("searchbox", {
      name: "Search files and text…",
    });

    // Act
    await userEvent.type(box, "pln");
    const files = screen
      .getAllByRole("button", { name: /plan/ })
      .map((button) => button.textContent);
    await userEvent.keyboard("{Enter}");
    const opened = useVault.getState().selected;
    await userEvent.clear(box);
    await userEvent.type(box, "idea");
    fireEvent.click(
      screen.getAllByRole("button", { name: /^ideas/ })[0] as HTMLElement,
      { metaKey: true },
    );

    // Assert
    expect(files[0]).toBe("planprojects");
    expect(opened).toBe("projects/plan.md");
    expect(useVault.getState().tabs).toEqual(["projects/plan.md", "ideas.md"]);
  });

  it("shows long text hits from shortly before the match", async () => {
    // Arrange
    searchHits = [
      {
        path: "ideas.md",
        line: 4,
        text: "A very long introduction that goes on and on before the word jade appears",
      },
    ];
    await openVault();
    await userEvent.click(screen.getByRole("button", { name: "Search" }));

    // Act
    await userEvent.type(
      screen.getByRole("searchbox", { name: "Search files and text…" }),
      "jade",
    );

    // Assert
    expect(screen.getByText("Searching…")).toBeInTheDocument();
    const hit = await screen.findByRole("button", { name: /appears/ });
    expect(hit.textContent).toBe("… and on before the word jade appears");
  });

  it("goes back to the tree from the search panel", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("button", { name: "Search" }));

    // Act
    const hint = screen.getByText(/Type to find files/);
    await userEvent.keyboard("{Escape}");

    // Assert
    expect(hint).not.toBeInTheDocument();
    expect(screen.getByRole("treeitem", { name: "ideas" })).toBeInTheDocument();
  });

  it("lists the backlinks of the open note", async () => {
    // Arrange
    await openNote("projects/plan.md");

    // Act
    const panel = await screen.findByRole("tabpanel", { name: "Backlinks" });
    await userEvent.click(
      within(panel).getByRole("button", { name: /see \[\[plan\]\]/ }),
    );

    // Assert
    await waitFor(() => expect(useVault.getState().selected).toBe("ideas.md"));
  });

  it("links an unlinked mention of the open note", async () => {
    // Arrange
    await openNote("projects/plan.md");
    const panel = await screen.findByRole("tabpanel", { name: "Backlinks" });
    await userEvent.click(
      within(panel).getByText("Unlinked mentions (1)", { exact: false }),
    );

    // Act
    await userEvent.click(within(panel).getByRole("button", { name: "Link" }));

    // Assert
    await waitFor(() =>
      expect(called("notes_link_mention")).toEqual([
        { source: "ideas.md", target: "projects/plan.md", start: 12 },
      ]),
    );
    await waitFor(() =>
      expect(called("notes_find_unlinked_mentions").length).toBeGreaterThan(1),
    );
  });

  it("restores an earlier version of the open note", async () => {
    // Arrange
    await openNote("projects/plan.md");
    await userEvent.click(screen.getByRole("tab", { name: "History" }));

    // Act
    await userEvent.click(
      await screen.findByRole("button", { name: /First draft/ }),
    );
    expect(await screen.findByText("old content")).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole("button", { name: "Restore this version" }),
    );

    // Assert
    await waitFor(() =>
      expect(called("notes_save_note")).toContainEqual({
        path: "projects/plan.md",
        content: "old content",
      }),
    );
  });

  it("synchronizes on demand and reports conflict copies", async () => {
    // Arrange
    await openVault();

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Sync now" }));

    // Assert
    expect(
      await screen.findByText(
        "Both devices changed “ideas.md”. The other version was saved as “ideas (conflict 2026-11-22 1030).md”.",
      ),
    ).toBeInTheDocument();
    expect(called("sync_synchronize")).toHaveLength(1);
  });

  it("shows the repository state", async () => {
    // Arrange
    // Act
    await openVault();

    // Assert
    expect(await screen.findByText("2 pending")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "⎇ main" })).toBeInTheDocument();
  });

  it("switches to another branch and reloads the vault", async () => {
    // Arrange
    await openVault();
    await userEvent.click(
      await screen.findByRole("button", { name: "⎇ main" }),
    );

    // Act
    await userEvent.click(
      await screen.findByRole("option", { name: /develop/ }),
    );

    // Assert
    await waitFor(() =>
      expect(called("sync_switch_branch")).toEqual([{ branch: "develop" }]),
    );
    await waitFor(() =>
      expect(called("notes_list_entries").length).toBeGreaterThan(1),
    );
  });

  it("closes the branch list when the current branch is chosen", async () => {
    // Arrange
    await openVault();
    await userEvent.click(
      await screen.findByRole("button", { name: "⎇ main" }),
    );

    // Act
    await userEvent.click(await screen.findByRole("option", { name: /main/ }));

    // Assert
    expect(called("sync_switch_branch")).toEqual([]);
    expect(screen.queryByRole("option")).not.toBeInTheDocument();
  });

  it("offers to version a folder that is not a repository", async () => {
    // Arrange
    status = { ...status, isRepository: false, branch: null, remote: null };
    await openVault();
    await userEvent.click(screen.getByRole("button", { name: "Settings" }));

    // Act
    await userEvent.click(
      await screen.findByRole("button", { name: "Version this folder" }),
    );

    // Assert
    await waitFor(() => expect(called("sync_init_repository")).toHaveLength(1));
  });

  it("saves the chosen language, theme, sync interval and properties display", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("button", { name: "Settings" }));
    const dialog = await screen.findByRole("dialog", { name: "Settings" });

    // Act
    await userEvent.selectOptions(
      within(dialog).getByLabelText("Language"),
      "es",
    );
    await userEvent.selectOptions(
      within(dialog).getByLabelText("Theme"),
      "dark",
    );
    await userEvent.selectOptions(
      within(dialog).getByLabelText("Properties in document"),
      "source",
    );
    const minutes = within(dialog).getByLabelText(
      "Sync every (minutes, 0 = off)",
    );
    await userEvent.clear(minutes);
    await userEvent.type(minutes, "15");
    await userEvent.click(within(dialog).getByRole("button", { name: "Save" }));

    // Assert
    await waitFor(() =>
      expect(called("preferences_update")).toContainEqual({
        locale: "es",
        theme: "dark",
        autoSyncMinutes: 15,
      }),
    );
    await waitFor(() =>
      expect(document.documentElement.dataset.theme).toBe("dark"),
    );
    expect(called("notes_set_properties_display")).toEqual([
      { mode: "source" },
    ]);
  });

  it("saves the spellcheck and Vim settings in the vault", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("button", { name: "Settings" }));
    const dialog = await screen.findByRole("dialog", { name: "Settings" });

    // Act
    await userEvent.click(within(dialog).getByLabelText("Spellcheck"));
    await userEvent.click(within(dialog).getByLabelText("Vim key bindings"));
    await userEvent.click(within(dialog).getByRole("button", { name: "Save" }));

    // Assert
    await waitFor(() =>
      expect(called("notes_set_editor_setting")).toEqual([
        { key: "spellcheck", enabled: false },
        { key: "vimMode", enabled: true },
      ]),
    );
  });

  it("stores the access token and the remote", async () => {
    // Arrange
    await openVault();
    await userEvent.click(screen.getByRole("button", { name: "Settings" }));
    const dialog = await screen.findByRole("dialog", { name: "Settings" });

    // Act
    await userEvent.type(
      within(dialog).getByLabelText("GitHub token"),
      "token-123",
    );
    const remote = within(dialog).getByLabelText("Remote repository");
    await userEvent.clear(remote);
    await userEvent.type(remote, "https://git.example.com/new.git");
    await userEvent.click(within(dialog).getByRole("button", { name: "Save" }));

    // Assert
    await waitFor(() =>
      expect(called("sync_store_access_token")).toContainEqual({
        token: "token-123",
      }),
    );
    expect(called("sync_connect_remote")).toContainEqual({
      url: "https://git.example.com/new.git",
    });
  });

  async function openVault() {
    const i18n = await createI18n("en");
    render(<Workspace i18n={i18n} />);
    await userEvent.click(await screen.findByRole("button", { name: /work/ }));
    await screen.findByRole("treeitem", { name: "ideas" });
  }

  async function openNote(path: string) {
    await openVault();
    useVault.getState().select(path);
    await screen.findByRole("heading", { level: 1, name: "plan" });
  }

  function called(command: string) {
    return calls
      .filter((call) => call.command === command)
      .map((call) => call.args);
  }

  function respond(command: string, args: Record<string, unknown>) {
    switch (command) {
      case "preferences_get":
        return preferences;
      case "preferences_update":
        preferences = {
          ...preferences,
          locale: args.locale as string | null,
          theme: args.theme as string,
          autoSyncMinutes: args.autoSyncMinutes as number,
        };
        return preferences;
      case "preferences_remember_command":
        preferences = {
          ...preferences,
          recentCommands: [args.id as string, ...preferences.recentCommands],
        };
        return preferences;
      case "notes_get_pinned_commands":
        return pinned;
      case "notes_set_pinned_commands":
        pinned = args.ids as string[];
        return null;
      case "notes_list_templates":
        return [];
      case "notes_open_vault":
        return { path: "/vaults/work", name: "work" };
      case "notes_list_entries":
        return [
          { path: "ideas.md", kind: "note" },
          { path: "projects", kind: "folder" },
          { path: "projects/plan.md", kind: "note" },
          { path: "Index.base", kind: "file" },
        ];
      case "sync_list_branches":
        return { current: "main", branches: ["develop", "main"] };
      case "notes_read_properties":
        return { properties: [], bodyStart: 0, valid: true };
      case "notes_get_properties_display":
        return "visible";
      case "notes_get_editor_settings":
        return { spellcheck: true, vimMode: false, livePreview: true };
      case "notes_get_hotkeys":
        return [];
      case "notes_get_files_and_links":
        return useFilesAndLinks.getInitialState();
      case "notes_list_bookmarks":
      case "notes_list_properties":
      case "notes_list_tags":
        return [];
      case "notes_read_note":
        return args.path === "ideas.md"
          ? "Notes about jade"
          : "current content";
      case "notes_query_base":
        return {
          views: [{ name: "Table", kind: "table" }],
          view: 0,
          columns: [{ key: "file.name", displayName: null, width: null }],
          rows: [
            {
              path: "ideas.md",
              group: { type: "null" },
              image: { type: "null" },
              cells: [{ type: "text", value: "ideas.md" }],
            },
          ],
          groupBy: null,
          cards: { size: null, fitContain: false, aspectRatio: null },
          summaries: [null],
          total: 1,
        };
      case "notes_search":
        return searchHits;
      case "notes_find_backlinks":
        return [{ source: "ideas.md", line: 3, text: "see [[plan]]" }];
      case "notes_graph":
        return {
          nodes: [
            { id: "ideas.md", resolved: true },
            { id: "projects/plan.md", resolved: true },
          ],
          links: [[0, 1]],
        };
      case "notes_find_unlinked_mentions":
        return [{ source: "ideas.md", line: 2, start: 12, text: "the plan" }];
      case "notes_link_mention":
        return true;
      case "notes_merge_note":
        return args.target;
      case "sync_get_status":
        return status;
      case "sync_has_access_token":
        return false;
      case "sync_list_note_history":
        return [
          {
            id: "b".repeat(40),
            summary: "Sync from laptop",
            author: "Example",
            epochSeconds: 1795000000,
          },
          {
            id: "a".repeat(40),
            summary: "First draft",
            author: "Example",
            epochSeconds: 1794000000,
          },
        ];
      case "sync_read_note_revision":
        return "old content";
      case "sync_synchronize":
        void emit("sync://finished", report());
        return report();
      default:
        return null;
    }
  }

  function report() {
    return {
      committed: true,
      changedPaths: ["ideas (conflict 2026-11-22 1030).md"],
      conflictCopies: [
        { original: "ideas.md", copy: "ideas (conflict 2026-11-22 1030).md" },
      ],
      pushed: true,
    };
  }
});
