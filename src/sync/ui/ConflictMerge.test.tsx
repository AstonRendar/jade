import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import {
  cleanup,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { useVault } from "../../notes/store/vaultStore";
import { ConflictMergeDialog } from "./ConflictMergeDialog";

describe("conflict merge dialog", () => {
  let calls: { command: string; args: Record<string, unknown> }[];

  beforeEach(() => {
    resetStores();
    calls = [];
    mockIPC((command, args) => {
      calls.push({ command, args: (args ?? {}) as Record<string, unknown> });
      if (command === "notes_read_note") {
        return "# Roma\nuno\ndos";
      }
      if (command === "notes_list_entries") {
        return [{ path: "Roma.md", kind: "note" }];
      }
      return null;
    });
    useVault.setState({
      vault: { path: "/vaults/v", name: "v" },
      selected: "Roma (conflict 2026-12-07 2130).md",
      tabs: ["Roma (conflict 2026-12-07 2130).md"],
    });
  });

  afterEach(() => {
    cleanup();
    clearMocks();
  });

  it("saves the chosen version of each change to the note and deletes the copy", async () => {
    // Arrange
    const onClose = vi.fn();
    const i18n = await createI18n("en");
    render(
      <I18nextProvider i18n={i18n}>
        <ConflictMergeDialog
          original="Roma.md"
          copy="Roma (conflict 2026-12-07 2130).md"
          copyContent={"# Roma\nuno\nDOS\ntres"}
          onClose={onClose}
        />
      </I18nextProvider>,
    );
    const change = await screen.findByRole("group", { name: "Change 1" });

    // Act
    await userEvent.click(within(change).getByRole("radio", { name: "Both" }));
    await userEvent.click(
      screen.getByRole("button", { name: "Save and delete the copy" }),
    );

    // Assert
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(calls).toContainEqual({
      command: "notes_save_note",
      args: { path: "Roma.md", content: "# Roma\nuno\ndos\nDOS\ntres" },
    });
    expect(calls).toContainEqual({
      command: "notes_delete_entry",
      args: { path: "Roma (conflict 2026-12-07 2130).md" },
    });
    expect(useVault.getState().selected).toBe("Roma.md");
  });
});
