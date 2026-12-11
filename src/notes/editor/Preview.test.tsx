import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resetStores } from "../../shared/testing/resetStores";
import { Preview } from "./Preview";

const mermaid = vi.hoisted(() => ({
  initialize: vi.fn(),
  render: vi.fn(),
}));
vi.mock("mermaid", () => ({ default: mermaid }));

describe("Preview", () => {
  beforeEach(() => {
    resetStores();
    mockIPC(() => null);
    mermaid.render.mockImplementation((_id: string, source: string) =>
      source.startsWith("graph")
        ? Promise.resolve({ svg: `<svg aria-label="diagram"></svg>` })
        : Promise.reject(new Error("Parse error")),
    );
  });

  afterEach(() => {
    clearMocks();
  });

  function renderPreview(source: string) {
    render(<Preview path="note.md" source={source} onFollow={vi.fn()} />);
  }

  it("draws Mermaid diagrams and shows the source of invalid ones", async () => {
    // Arrange
    const source =
      "```mermaid\ngraph TD\n  A --> B\n```\n\n```mermaid\nnonsense\n```";

    // Act
    renderPreview(source);

    // Assert
    await waitFor(() =>
      expect(document.querySelector("svg[aria-label=diagram]")).not.toBeNull(),
    );
    expect(await screen.findByText("nonsense")).toBeInTheDocument();
    expect(mermaid.initialize).toHaveBeenCalledWith(
      expect.objectContaining({ securityLevel: "strict" }),
    );
  });

  it("follows links, in a new tab with Mod or the middle button and in a new pane with Mod+Alt", async () => {
    // Arrange
    const onFollow = vi.fn();
    render(
      <Preview
        path="note.md"
        source="See [[Plan#Goals]]."
        onFollow={onFollow}
      />,
    );
    await waitFor(() =>
      expect(document.querySelector("a[data-target]")).not.toBeNull(),
    );
    const link = document.querySelector("a[data-target]") as HTMLElement;

    // Act
    await userEvent.click(link);
    fireEvent.click(link, { metaKey: true });
    fireEvent.click(link, { metaKey: true, altKey: true });
    await userEvent.pointer({ keys: "[MouseMiddle]", target: link });

    // Assert
    expect(onFollow.mock.calls).toEqual([
      ["Plan#Goals", "here"],
      ["Plan#Goals", "tab"],
      ["Plan#Goals", "split"],
      ["Plan#Goals", "tab"],
    ]);
  });

  it("scrolls to a footnote when its reference is clicked", async () => {
    // Arrange
    const scrolled = vi.fn();
    Element.prototype.scrollIntoView = scrolled;
    renderPreview("Claim[^1].\n\n[^1]: Source.");

    // Act
    await userEvent.click(screen.getByRole("link", { name: "[1]" }));

    // Assert
    expect(scrolled).toHaveBeenCalledTimes(1);
    expect(scrolled.mock.contexts[0]).toHaveTextContent("Source.");
  });
});
