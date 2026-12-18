import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { CanvasView } from "../../shared/bindings/CanvasView";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { CanvasBoard } from "./CanvasBoard";

const BOARD = "Ideas/Board.canvas";

describe("CanvasBoard", () => {
  let saved: CanvasView[];

  beforeEach(() => {
    resetStores();
    saved = [];
    mockIPC((command, args) => {
      const values = (args ?? {}) as Record<string, unknown>;
      switch (command) {
        case "notes_read_canvas":
          return board();
        case "notes_save_canvas":
          saved.push(values.canvas as CanvasView);
          return null;
        case "notes_resolve_links":
          return (values.targets as string[]).map((target) => ({
            target,
            path: `${target}.md`,
          }));
        case "notes_read_note":
          return "Rome is **warm**.";
        default:
          return null;
      }
    });
  });

  afterEach(() => {
    clearMocks();
  });

  async function renderBoard() {
    const i18n = await createI18n("en");
    const view = render(
      <I18nextProvider i18n={i18n}>
        <CanvasBoard path={BOARD} />
      </I18nextProvider>,
    );
    await screen.findByText("Plan");
    return view;
  }

  it("shows text, notes, web pages, groups and edges", async () => {
    // Act
    const { container } = await renderBoard();

    // Assert
    expect(screen.getByText("Plan").tagName).toBe("STRONG");
    expect(await screen.findByText("warm")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "https://example.com" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Trip")).toBeInTheDocument();
    expect(container.querySelectorAll("svg g")).toHaveLength(1);
  });

  it("adds a card with a double click and saves its text", async () => {
    // Arrange
    await renderBoard();

    // Act
    fireEvent.doubleClick(screen.getByLabelText("Canvas"));
    await userEvent.type(screen.getByLabelText("Card text"), "New idea");

    // Assert
    await waitFor(() => expect(saved.length).toBeGreaterThan(0), {
      timeout: 2000,
    });
    expect(saved.at(-1)?.nodes.at(-1)).toMatchObject({
      kind: "text",
      text: "New idea",
    });
  });

  it("removes the selected card with its edges", async () => {
    // Arrange
    const { container } = await renderBoard();
    const card = cardAt(container, '[data-node="a"]');

    // Act
    fireEvent.pointerDown(card, { button: 0 });
    fireEvent.pointerUp(card);
    fireEvent.keyDown(screen.getByLabelText("Canvas"), { key: "Delete" });

    // Assert
    await waitFor(() => expect(saved).toHaveLength(1), { timeout: 2000 });
    expect(saved[0]?.nodes.map((node) => node.id)).toEqual(["g", "n", "l"]);
    expect(saved[0]?.edges).toEqual([]);
  });

  it("connects two cards by dragging from a side", async () => {
    // Arrange
    const { container } = await renderBoard();
    const card = cardAt(container, '[data-node="l"]');
    const target = cardAt(container, '[data-node="a"]');
    fireEvent.pointerDown(card, { button: 0 });
    fireEvent.pointerUp(card);
    document.elementFromPoint = () => target;

    // Act
    const connector = cardAt(container, '[data-node="l"] [data-side="left"]');
    fireEvent.pointerDown(connector);
    fireEvent.pointerMove(screen.getByLabelText("Canvas"));
    fireEvent.pointerUp(screen.getByLabelText("Canvas"));

    // Assert
    await waitFor(() => expect(saved).toHaveLength(1), { timeout: 2000 });
    expect(saved[0]?.edges.at(-1)).toMatchObject({
      fromNode: "l",
      fromSide: "left",
      toNode: "a",
    });
  });

  it("adds a web page from the toolbar", async () => {
    // Arrange
    await renderBoard();

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Add web page" }));
    await userEvent.type(
      screen.getByLabelText("Web address"),
      "https://example.org{enter}",
    );
    await act(() => new Promise((resolve) => setTimeout(resolve, 600)));

    // Assert
    expect(saved.at(-1)?.nodes.at(-1)).toMatchObject({
      kind: "link",
      url: "https://example.org",
    });
  });
});

function board(): CanvasView {
  const node = {
    text: null,
    file: null,
    subpath: null,
    url: null,
    label: null,
    color: null,
    width: 250,
    height: 60,
  };
  return {
    nodes: [
      {
        ...node,
        id: "g",
        kind: "group",
        label: "Trip",
        x: -20,
        y: -40,
        width: 900,
        height: 500,
      },
      { ...node, id: "a", kind: "text", text: "**Plan**", x: 0, y: 0 },
      { ...node, id: "n", kind: "file", file: "Trips/Rome.md", x: 300, y: 0 },
      {
        ...node,
        id: "l",
        kind: "link",
        url: "https://example.com",
        x: 0,
        y: 200,
        color: "4",
      },
    ],
    edges: [
      {
        id: "e",
        fromNode: "a",
        fromSide: "right",
        toNode: "n",
        toSide: null,
        label: "visit",
        color: null,
      },
    ],
  };
}

function cardAt(container: HTMLElement, selector: string): HTMLElement {
  const element = container.querySelector<HTMLElement>(selector);
  if (element === null) {
    throw new Error(`no ${selector}`);
  }
  return element;
}
