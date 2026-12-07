import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SnapshotView } from "../../shared/bindings/SnapshotView";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { useVault } from "../store/vaultStore";
import { FileRecoveryDialog } from "./FileRecoveryDialog";

const MORNING = Date.UTC(2026, 11, 7, 9, 30);
const NOON = Date.UTC(2026, 11, 7, 12, 0);
const SNAPSHOTS: SnapshotView[] = [
  { path: "ideas.md", takenAt: NOON },
  { path: "ideas.md", takenAt: MORNING },
  { path: "old/gone.md", takenAt: MORNING },
];

describe("FileRecoveryDialog", () => {
  let saved: Record<string, unknown>[];

  beforeEach(() => {
    resetStores();
    saved = [];
    mockIPC((command, args) => {
      const values = (args ?? {}) as Record<string, unknown>;
      if (command === "notes_list_snapshots") {
        return SNAPSHOTS;
      }
      if (command === "notes_read_snapshot") {
        return `${values.path as string} at ${values.takenAt as number}`;
      }
      if (command === "notes_save_note") {
        saved.push(values);
        return null;
      }
      if (command === "notes_list_entries") {
        return [{ path: "ideas.md", kind: "note" }];
      }
      return null;
    });
    useVault.setState({
      vault: { path: "/vaults/work", name: "work" },
      entries: [{ path: "ideas.md", kind: "note" }],
    });
  });

  afterEach(async () => {
    cleanup();
    await new Promise((resolve) => setTimeout(resolve, 0));
    clearMocks();
  });

  async function renderDialog(onClose = vi.fn()) {
    const i18n = await createI18n("en");
    render(
      <I18nextProvider i18n={i18n}>
        <FileRecoveryDialog onClose={onClose} />
      </I18nextProvider>,
    );
    await screen.findByRole("button", { name: "ideas.md" });
  }

  it("lists the snapshotted notes and marks deleted ones", async () => {
    // Arrange
    await renderDialog();

    // Act
    await userEvent.type(
      screen.getByRole("searchbox", { name: "Filter notes" }),
      "gone",
    );

    // Assert
    expect(screen.queryByRole("button", { name: "ideas.md" })).toBeNull();
    expect(
      screen.getByRole("button", { name: "old/gone.md · deleted" }),
    ).toBeInTheDocument();
  });

  it("restores a snapshot of a deleted note and opens it", async () => {
    // Arrange
    const onClose = vi.fn();
    await renderDialog(onClose);
    await userEvent.click(
      screen.getByRole("button", { name: "old/gone.md · deleted" }),
    );

    // Act
    await userEvent.click(screen.getByRole("button", { name: /9:30/ }));
    await screen.findByText(`old/gone.md at ${MORNING}`);
    await userEvent.click(screen.getByRole("button", { name: "Restore" }));

    // Assert
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(saved).toEqual([
      { path: "old/gone.md", content: `old/gone.md at ${MORNING}` },
    ]);
    expect(useVault.getState().selected).toBe("old/gone.md");
  });

  it("lists the snapshots of a note newest first", async () => {
    // Arrange
    await renderDialog();

    // Act
    await userEvent.click(screen.getByRole("button", { name: "ideas.md" }));

    // Assert
    const times = screen
      .getAllByRole("button", { name: /Dec 7, 2026/ })
      .map((button) => button.textContent);
    expect(times).toHaveLength(2);
    expect(times[0]).toMatch(/12:00/);
  });
});
