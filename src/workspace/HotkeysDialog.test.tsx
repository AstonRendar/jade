import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useHotkeys } from "../notes/store/hotkeyStore";
import { createI18n } from "../shared/i18n";
import { resetStores } from "../shared/testing/resetStores";
import type { Command } from "./commands";
import { HotkeysDialog } from "./HotkeysDialog";

const COMMANDS: Command[] = [
  {
    id: "switcher:open",
    label: "commands.openSwitcher",
    hotkey: "Mod+O",
    run: vi.fn(),
  },
  { id: "random-note", label: "commands.randomNote", run: vi.fn() },
];

describe("HotkeysDialog", () => {
  let saved: Record<string, unknown>[];

  beforeEach(() => {
    resetStores();
    saved = [];
    mockIPC((command, args) => {
      if (command === "notes_set_hotkeys") {
        saved.push(args as Record<string, unknown>);
      }
      return null;
    });
  });

  afterEach(() => {
    clearMocks();
  });

  async function renderDialog() {
    const i18n = await createI18n("en");
    render(
      <I18nextProvider i18n={i18n}>
        <HotkeysDialog commands={COMMANDS} onClose={vi.fn()} />
      </I18nextProvider>,
    );
  }

  it("records a new hotkey for a command", async () => {
    // Arrange
    await renderDialog();

    // Act
    await userEvent.click(
      screen.getByRole("button", {
        name: "Add a hotkey to “Open random note”",
      }),
    );
    await userEvent.keyboard("{Control>}r{/Control}");

    // Assert
    await waitFor(() =>
      expect(saved).toEqual([
        {
          command: "random-note",
          hotkeys: [{ modifiers: ["Mod"], key: "R" }],
        },
      ]),
    );
    expect(useHotkeys.getState().custom["random-note"]).toHaveLength(1);
  });

  it("removes a default hotkey and restores it", async () => {
    // Arrange
    await renderDialog();

    // Act
    await userEvent.click(
      screen.getByRole("button", { name: "Remove Ctrl+O" }),
    );
    await userEvent.click(
      await screen.findByRole("button", {
        name: "Restore the default hotkeys of “Open note”",
      }),
    );

    // Assert
    expect(saved).toEqual([
      { command: "switcher:open", hotkeys: [] },
      { command: "switcher:open", hotkeys: null },
    ]);
    expect(await screen.findByText("Ctrl+O")).toBeInTheDocument();
  });

  it("marks a hotkey used by another command", async () => {
    // Arrange
    useHotkeys.setState({
      custom: { "random-note": [{ modifiers: ["Mod"], key: "O" }] },
    });

    // Act
    await renderDialog();

    // Assert
    expect(
      screen.getAllByTitle("Another command uses this hotkey"),
    ).toHaveLength(2);
  });
});
