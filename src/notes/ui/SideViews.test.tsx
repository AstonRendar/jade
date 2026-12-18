import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { useEditor } from "../store/editorStore";
import { useReveal } from "../store/revealStore";
import { useSearch } from "../store/searchStore";
import { useVault } from "../store/vaultStore";
import { FootnotesPanel } from "./FootnotesPanel";
import { OutgoingLinksPanel } from "./OutgoingLinksPanel";
import { OutlinePanel } from "./OutlinePanel";
import { TagsPanel } from "./TagsPanel";

const NOTE =
  "---\ntipo: torre\n---\n# Torre\nVer [[Ana]] y [[Nadie]].\n## Origen\n";

describe("side views", () => {
  let followed: string[];

  beforeEach(() => {
    resetStores();
    followed = [];
    useEditor.setState({ path: "Torre.md", saved: NOTE, draft: NOTE });
    mockIPC((command, args) => {
      const values = (args ?? {}) as Record<string, unknown>;
      if (command === "notes_list_outgoing_links") {
        return ["Ana", "Nadie"]
          .filter((target) => (values.text as string).includes(`[[${target}]]`))
          .map((target) => ({
            target,
            path: target === "Ana" ? "Personajes/Ana.md" : null,
          }));
      }
      if (command === "notes_follow_link") {
        followed.push(values.target as string);
        return { path: "Nadie.md", created: true };
      }
      if (command === "notes_list_tags") {
        return [
          { name: "idea", count: 1 },
          { name: "Lugar", count: 1 },
          { name: "lugar/torre", count: 2 },
          { name: "Lugar/Bosque", count: 1 },
        ];
      }
      if (command === "notes_list_entries") {
        return [];
      }
      if (command === "notes_find_outgoing_mentions") {
        const start = (values.content as string).indexOf("Origen");
        return [
          {
            target: "Lugares/Origen.md",
            start,
            end: start + 6,
            text: "Origen",
            link: "[[Origen]]",
          },
        ];
      }
      return null;
    });
  });

  afterEach(() => {
    cleanup();
    clearMocks();
  });

  it("jumps to a heading of the outline", async () => {
    // Arrange
    await renderWith(<OutlinePanel />);

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Origen" }));

    // Assert
    expect(
      screen.getAllByRole("button").map((button) => button.textContent),
    ).toEqual(["Torre", "Origen"]);
    expect(useReveal.getState().request).toEqual({
      line: 3,
      heading: 1,
      offset: null,
      id: 1,
    });
  });

  it("jumps to a footnote", async () => {
    // Arrange
    useEditor.setState({ draft: "Roma[^1]\n\n[^1]: Fundada en 753 a. C.\n" });
    await renderWith(<FootnotesPanel />);

    // Act
    await userEvent.click(screen.getByRole("button", { name: /\[\^1\]/ }));

    // Assert
    expect(useReveal.getState().request).toMatchObject({ line: 3 });
  });

  it("drags a section of the outline below another one", async () => {
    // Arrange
    useEditor.setState({ draft: "# A\na\n# B\nb\n" });
    await renderWith(<OutlinePanel />);
    const a = screen.getByRole("button", { name: "A" });
    const b = screen.getByRole("button", { name: "B" });

    // Act
    fireEvent.dragStart(a);
    fireEvent.dragOver(b, { clientY: 10 });
    fireEvent.drop(b, { clientY: 10 });

    // Assert
    expect(useEditor.getState().draft).toBe("# B\nb\n# A\na\n");
  });

  it("lists outgoing links, opening resolved ones and creating missing ones", async () => {
    // Arrange
    await renderWith(<OutgoingLinksPanel />);

    // Act
    await userEvent.click(await screen.findByRole("button", { name: /^Ana/ }));
    const opened = useVault.getState().selected;
    await userEvent.click(screen.getByRole("button", { name: "Nadie" }));

    // Assert
    expect(opened).toBe("Personajes/Ana.md");
    expect(screen.getByText("Not created yet")).toBeInTheDocument();
    await waitFor(() => expect(followed).toEqual(["Nadie"]));
  });

  it("links a mention of another note in the open note", async () => {
    // Arrange
    await renderWith(<OutgoingLinksPanel />);
    await userEvent.click(
      await screen.findByText("Unlinked mentions (1)", { exact: false }),
    );

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Link" }));

    // Assert
    expect(useEditor.getState().draft).toBe(
      "---\ntipo: torre\n---\n# Torre\nVer [[Ana]] y [[Nadie]].\n## [[Origen]]\n",
    );
  });

  it("shows nested tags as a tree and searches the clicked tag", async () => {
    // Arrange
    await renderWith(<TagsPanel />);

    // Act
    const top = (await screen.findAllByRole("treeitem")).map(
      (item) => item.textContent,
    );
    await userEvent.click(screen.getByRole("button", { name: "Lugar" }));
    const nested = screen
      .getAllByRole("treeitem")
      .map((item) => item.textContent);
    await userEvent.click(screen.getByRole("button", { name: "#torre" }));

    // Assert
    expect(top).toEqual(["#idea1", "▸#Lugar4"]);
    expect(nested).toEqual([
      "#idea1",
      "▾#Lugar4#torre2#Bosque1",
      "#torre2",
      "#Bosque1",
    ]);
    expect(useSearch.getState()).toMatchObject({
      open: true,
      query: "#Lugar/torre",
    });
  });

  async function renderWith(panel: ReactNode) {
    const i18n = await createI18n("en");
    render(<I18nextProvider i18n={i18n}>{panel}</I18nextProvider>);
  }
});
