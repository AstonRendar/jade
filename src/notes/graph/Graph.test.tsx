import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { GraphView } from "../../shared/bindings/GraphView";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { useVault } from "../store/vaultStore";
import { GraphCanvas } from "./GraphCanvas";
import { LocalGraphPanel } from "./LocalGraphPanel";

const GRAPH: GraphView = {
  nodes: [
    { id: "a.md", resolved: true },
    { id: "dir/b.md", resolved: true },
    { id: "c.md", resolved: true },
    { id: "Falta", resolved: false },
  ],
  links: [
    [0, 1],
    [1, 2],
    [0, 3],
  ],
};

describe("graph", () => {
  beforeEach(() => {
    resetStores();
    mockIPC((command) => (command === "notes_graph" ? GRAPH : null));
  });

  afterEach(() => {
    cleanup();
    clearMocks();
  });

  async function renderWithI18n(node: React.ReactNode) {
    const i18n = await createI18n("en");
    render(<I18nextProvider i18n={i18n}>{node}</I18nextProvider>);
  }

  it("draws notes and links and opens the clicked note", async () => {
    // Arrange
    const onOpen = vi.fn();
    await renderWithI18n(
      <GraphCanvas graph={GRAPH} current="a.md" onOpen={onOpen} />,
    );

    // Act
    await userEvent.click(screen.getByRole("button", { name: "b" }));
    await userEvent.click(screen.getByRole("button", { name: "Falta" }));

    // Assert
    expect(document.querySelectorAll("line")).toHaveLength(3);
    expect(onOpen).toHaveBeenCalledTimes(1);
    expect(onOpen).toHaveBeenCalledWith("dir/b.md");
  });

  it("shows the notes linked to the open one in the local graph", async () => {
    // Arrange
    await renderWithI18n(<LocalGraphPanel path="dir/b.md" />);

    // Act
    await screen.findByRole("button", { name: "a" });
    await userEvent.click(screen.getByRole("button", { name: "c" }));

    // Assert
    expect(screen.queryByRole("button", { name: "Falta" })).toBeNull();
    expect(useVault.getState().selected).toBe("c.md");
  });
});
