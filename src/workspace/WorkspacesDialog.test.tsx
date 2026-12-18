import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useVault } from "../notes/store/vaultStore";
import { createI18n } from "../shared/i18n";
import { resetStores } from "../shared/testing/resetStores";
import { WorkspacesDialog } from "./WorkspacesDialog";

describe("WorkspacesDialog", () => {
  let invoked: [string, unknown][];
  let names: string[];

  beforeEach(() => {
    resetStores();
    invoked = [];
    names = ["Reading"];
    mockIPC((command, args) => {
      invoked.push([command, args]);
      switch (command) {
        case "notes_list_workspaces":
          return { names, active: "Reading" };
        case "notes_save_workspace":
          names = [...names, (args as { name: string }).name];
          return null;
        case "notes_delete_workspace":
          names = names.filter(
            (name) => name !== (args as { name: string }).name,
          );
          return null;
        case "notes_load_workspace":
          return {
            panes: [
              { tabs: ["a.md", "gone.md"], selected: "a.md", stacked: false },
              { tabs: ["b.md"], selected: "b.md", stacked: true },
            ],
            direction: "column",
            active: 1,
          };
        default:
          return null;
      }
    });
    useVault.setState({
      vault: { path: "/vaults/work", name: "work" },
      entries: [
        { path: "a.md", kind: "note" },
        { path: "b.md", kind: "note" },
      ] as never,
    });
    useVault.getState().select("a.md");
  });

  afterEach(() => {
    clearMocks();
  });

  async function renderDialog(onClose = vi.fn()) {
    const i18n = await createI18n("en");
    render(
      <I18nextProvider i18n={i18n}>
        <WorkspacesDialog onClose={onClose} />
      </I18nextProvider>,
    );
    return onClose;
  }

  it("saves the open tabs under a name and deletes a workspace", async () => {
    // Arrange
    await renderDialog();
    const input = await screen.findByLabelText("Workspace name");
    await waitFor(() => expect(input).toHaveValue("Reading"));

    // Act
    await userEvent.clear(input);
    await userEvent.type(input, "Writing{Enter}");
    await screen.findByText("Writing");
    await userEvent.click(
      screen.getByRole("button", { name: "Delete workspace Reading" }),
    );

    // Assert
    const save = invoked.find(
      ([command]) => command === "notes_save_workspace",
    );
    expect(save?.[1]).toEqual({
      name: "Writing",
      layout: {
        panes: [{ tabs: ["a.md"], selected: "a.md", stacked: false }],
        active: 0,
        direction: "row",
      },
    });
    await waitFor(() => expect(screen.queryByText("Reading")).toBeNull());
  });

  it("loads a workspace without the files that no longer exist", async () => {
    // Arrange
    const onClose = await renderDialog();
    const item = (await screen.findByText("Reading")).closest(
      "li",
    ) as HTMLElement;

    // Act
    await userEvent.click(within(item).getByRole("button", { name: "Load" }));

    // Assert
    expect(onClose).toHaveBeenCalled();
    await waitFor(() => expect(useVault.getState().panes).toHaveLength(2));
    const { panes, direction, selected } = useVault.getState();
    expect(panes.map(({ tabs, stacked }) => ({ tabs, stacked }))).toEqual([
      { tabs: ["a.md"], stacked: false },
      { tabs: ["b.md"], stacked: true },
    ]);
    expect(direction).toBe("column");
    expect(selected).toBe("b.md");
  });
});
