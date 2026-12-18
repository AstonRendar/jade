import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { useSearch } from "../notes/store/searchStore";
import { useVault } from "../notes/store/vaultStore";
import { resetStores } from "../shared/testing/resetStores";
import { followJadeLink } from "./followJadeLink";

describe("followJadeLink", () => {
  let opened: string[];

  beforeEach(() => {
    resetStores();
    opened = [];
    mockIPC((command, args) => {
      const values = (args ?? {}) as Record<string, unknown>;
      switch (command) {
        case "preferences_get":
          return {
            locale: null,
            theme: "system",
            autoSyncMinutes: 5,
            recentVaults: ["/vaults/home", "/vaults/work"],
            recentCommands: [],
          };
        case "notes_open_vault": {
          const path = values.path as string;
          opened.push(path);
          return { path, name: path.split("/").pop() };
        }
        case "notes_list_entries":
          return [{ path: "projects/plan.md", kind: "note" }];
        case "notes_resolve_files":
          return (values.targets as string[]).map((target) => ({
            target,
            path: target === "plan" ? "projects/plan.md" : null,
          }));
        default:
          return null;
      }
    });
  });

  afterEach(() => {
    clearMocks();
  });

  it("opens the named vault and the note", async () => {
    // Act
    await followJadeLink("jade://open?vault=work&file=plan");

    // Assert
    expect(opened).toEqual(["/vaults/work"]);
    expect(useVault.getState().selected).toBe("projects/plan.md");
  });

  it("searches in the open vault without reopening it", async () => {
    // Arrange
    await followJadeLink("jade://open?vault=work");

    // Act
    await followJadeLink("jade://search?vault=work&query=tag%3A%23todo");

    // Assert
    expect(opened).toEqual(["/vaults/work"]);
    expect(useSearch.getState()).toMatchObject({
      open: true,
      query: "tag:#todo",
    });
  });

  it("reports unknown vaults and missing notes", async () => {
    // Act
    const unknownVault = followJadeLink("jade://open?vault=nowhere");
    const missingNote = followJadeLink("jade://open?vault=home&file=gone");

    // Assert
    await expect(unknownVault).rejects.toEqual({
      code: "vault_not_found",
      params: {},
    });
    await expect(missingNote).rejects.toEqual({
      code: "not_found",
      params: { path: "gone" },
    });
  });
});
