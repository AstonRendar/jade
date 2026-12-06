import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { resetStores } from "../../shared/testing/resetStores";
import { useVault } from "../store/vaultStore";
import { openDailyNote } from "./dailyNote";

describe("openDailyNote", () => {
  let opened: Record<string, unknown>[];

  beforeEach(() => {
    resetStores();
    opened = [];
    mockIPC((command, args) => {
      if (command === "notes_open_daily_note") {
        opened.push(args as Record<string, unknown>);
        return { path: "Diario/2026-12-06.md", created: true };
      }
      if (command === "notes_list_entries") {
        return [{ path: "Diario/2026-12-06.md", kind: "note" }];
      }
      return null;
    });
    useVault.setState({ vault: { path: "/vaults/torres", name: "torres" } });
  });

  afterEach(() => clearMocks());

  it("opens today's note in local time and lists it when created", async () => {
    // Arrange
    const now = new Date(2026, 11, 6, 9, 5);

    // Act
    await openDailyNote(now);

    // Assert
    expect(opened).toEqual([{ date: "2026-12-06", hour: 9, minute: 5 }]);
    expect(useVault.getState().selected).toBe("Diario/2026-12-06.md");
    expect(useVault.getState().entries.map((entry) => entry.path)).toEqual([
      "Diario/2026-12-06.md",
    ]);
  });
});
