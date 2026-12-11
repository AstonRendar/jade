import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { resetStores } from "../../shared/testing/resetStores";
import { useVault } from "./vaultStore";

describe("vault tabs", () => {
  beforeEach(() => {
    resetStores();
    mockIPC((command) => (command === "notes_list_entries" ? [] : null));
    useVault.setState({ vault: { path: "/vaults/work", name: "work" } });
  });

  afterEach(() => {
    clearMocks();
  });

  function state() {
    const { tabs, selected } = useVault.getState();
    return { tabs, selected };
  }

  it("opens a note in the current tab and an open note by switching to it", () => {
    // Arrange
    const vault = useVault.getState();

    // Act
    vault.select("a.md");
    vault.select("b.md");
    vault.openInNewTab("c.md");
    vault.select("b.md");

    // Assert
    expect(state()).toEqual({ tabs: ["b.md", "c.md"], selected: "b.md" });
  });

  it("opens new tabs next to the current one", () => {
    // Arrange
    const vault = useVault.getState();
    vault.select("a.md");
    vault.openInNewTab("b.md");
    vault.select("a.md");

    // Act
    vault.openInNewTab("c.md");
    vault.openInNewTab("c.md");

    // Assert
    expect(state()).toEqual({
      tabs: ["a.md", "c.md", "b.md"],
      selected: "c.md",
    });
  });

  it("closes tabs and activates the neighbour of the closed active tab", () => {
    // Arrange
    const vault = useVault.getState();
    vault.select("a.md");
    vault.openInNewTab("b.md");
    vault.openInNewTab("c.md");

    // Act
    vault.closeTab("a.md");
    const afterInactive = state();
    vault.closeTab("c.md");
    const afterLast = state();
    vault.closeTab("b.md");

    // Assert
    expect(afterInactive).toEqual({ tabs: ["b.md", "c.md"], selected: "c.md" });
    expect(afterLast).toEqual({ tabs: ["b.md"], selected: "b.md" });
    expect(state()).toEqual({ tabs: [], selected: null });
  });

  it("cycles through the tabs in both directions", () => {
    // Arrange
    const vault = useVault.getState();
    vault.cycleTab(1);
    vault.select("a.md");
    vault.openInNewTab("b.md");

    // Act
    vault.cycleTab(1);
    const forward = state().selected;
    vault.cycleTab(-1);

    // Assert
    expect(forward).toBe("a.md");
    expect(state().selected).toBe("b.md");
  });

  it("follows renamed notes and folders and drops deleted ones", async () => {
    // Arrange
    const vault = useVault.getState();
    vault.select("notes/a.md");
    vault.openInNewTab("notes/b.md");
    vault.openInNewTab("c.md");
    vault.select("notes/b.md");

    // Act
    await vault.rename("notes", "archive");
    const renamed = state();
    await vault.remove("archive");

    // Assert
    expect(renamed).toEqual({
      tabs: ["archive/a.md", "archive/b.md", "c.md"],
      selected: "archive/b.md",
    });
    expect(state()).toEqual({ tabs: ["c.md"], selected: "c.md" });
  });

  it("forgets the tabs when the vault closes", () => {
    // Arrange
    useVault.getState().select("a.md");

    // Act
    useVault.getState().close();

    // Assert
    expect(state()).toEqual({ tabs: [], selected: null });
  });

  it("replaces the merged note's tab with the note it was merged into", async () => {
    // Arrange
    const vault = useVault.getState();
    vault.select("a.md");
    vault.openInNewTab("b.md");
    vault.openInNewTab("c.md");

    // Act
    await vault.merge("c.md", "a.md");

    // Assert
    expect(state()).toEqual({ tabs: ["a.md", "b.md"], selected: "a.md" });
  });

  it("moves a tab before another one or to the end", () => {
    // Arrange
    const vault = useVault.getState();
    vault.select("a.md");
    vault.openInNewTab("b.md");
    vault.openInNewTab("c.md");

    // Act
    vault.moveTab("c.md", "a.md");
    vault.moveTab("a.md", null);

    // Assert
    expect(state()).toEqual({
      tabs: ["c.md", "b.md", "a.md"],
      selected: "c.md",
    });
  });

  it("closes the other tabs or every tab", () => {
    // Arrange
    const vault = useVault.getState();
    vault.select("a.md");
    vault.openInNewTab("b.md");
    vault.openInNewTab("c.md");

    // Act
    vault.closeOtherTabs("b.md");
    const others = state();
    vault.closeAllTabs();

    // Assert
    expect(others).toEqual({ tabs: ["b.md"], selected: "b.md" });
    expect(state()).toEqual({ tabs: [], selected: null });
  });
});

describe("remembered tabs", () => {
  beforeEach(() => {
    resetStores();
    localStorage.clear();
    mockIPC((command) => {
      if (command === "notes_open_vault") {
        return { path: "/vaults/work", name: "work" };
      }
      if (command === "notes_list_entries") {
        return [
          { path: "a.md", kind: "note" },
          { path: "b.md", kind: "note" },
        ];
      }
      return null;
    });
  });

  afterEach(() => {
    clearMocks();
    localStorage.clear();
  });

  it("reopens the vault with the tabs it had, leaving out missing files", async () => {
    // Arrange
    await useVault.getState().open("/vaults/work");
    useVault.getState().select("a.md");
    useVault.getState().openInNewTab("gone.md");
    useVault.getState().openInNewTab("b.md");
    useVault.getState().close();

    // Act
    await useVault.getState().open("/vaults/work");

    // Assert
    const { tabs, selected } = useVault.getState();
    expect({ tabs, selected }).toEqual({
      tabs: ["a.md", "b.md"],
      selected: "b.md",
    });
  });
});
