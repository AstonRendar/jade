import { CompletionContext } from "@codemirror/autocomplete";
import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import {
  completeNote,
  completeSubpath,
  wikilinkAt,
  wikilinkReferenceAt,
} from "./wikilinks";

describe("wikilinkAt", () => {
  it("finds the target of the link under the cursor", () => {
    // Arrange
    const line = "see [[Plan#Goals|the plan]] and [[Ideas]]";

    // Act
    const targets = [
      wikilinkAt(line, 8),
      wikilinkAt(line, 35),
      wikilinkAt(line, 1),
    ];

    // Assert
    expect(targets).toEqual(["Plan", "Ideas", null]);
    expect(wikilinkReferenceAt(line, 8)).toBe("Plan#Goals");
  });
});

describe("completeSubpath", () => {
  it("offers the headings or block ids of the linked note", async () => {
    // Arrange
    const notes: Record<string, string> = {
      Plan: "# Plan\n## Goals\nShip it ^ship\n",
      "": "# Here\n",
    };
    const read = (target: string) => Promise.resolve(notes[target] ?? null);

    // Act
    const headings = await completeSubpath(contextAt("see [[Plan#Go"), read);
    const blocks = await completeSubpath(contextAt("see [[Plan#^s"), read);
    const here = await completeSubpath(contextAt("# Here\n[[#"), read);

    // Assert
    expect(headings?.from).toBe(11);
    expect(headings?.options.map((option) => option.label)).toEqual([
      "Plan",
      "Goals",
    ]);
    expect(blocks?.from).toBe(12);
    expect(blocks?.options.map((option) => option.label)).toEqual(["ship"]);
    expect(here?.options.map((option) => option.label)).toEqual(["Here"]);
  });
});

describe("completeSubpath blocks", () => {
  it("links a block without an id, writing a new id into the linked note", async () => {
    // Arrange
    const plan = "# Plan\n\nFirst idea\n\n- item two ^two\n";
    const written: [string, string][] = [];
    const doc = "see [[Plan#^fir";
    const view = new EditorView({ state: EditorState.create({ doc }) });
    const result = await completeSubpath(
      contextAt(doc),
      async () => plan,
      async (target, content) => void written.push([target, content]),
      () => "abc123",
    );
    const option = result?.options.find((each) => each.label === "First idea");

    // Act
    if (option && typeof option.apply === "function") {
      option.apply(view, option, result?.from ?? 0, doc.length);
    }

    // Assert
    expect(result?.options.map((each) => [each.label, each.detail])).toEqual([
      ["First idea", undefined],
      ["two", "item two"],
    ]);
    expect(view.state.doc.toString()).toBe("see [[Plan#^abc123");
    await waitFor(() =>
      expect(written).toEqual([
        ["Plan", "# Plan\n\nFirst idea ^abc123\n\n- item two ^two\n"],
      ]),
    );
    view.destroy();
  });

  it("adds the new id to a block of the note being edited", async () => {
    // Arrange
    const doc = "Para one\n\n[[#^";
    const view = new EditorView({ state: EditorState.create({ doc }) });
    const result = await completeSubpath(
      contextAt(doc),
      async () => null,
      async () => {},
      () => "abc123",
    );
    const [option] = result?.options ?? [];

    // Act
    if (option && typeof option.apply === "function") {
      option.apply(view, option, result?.from ?? 0, doc.length);
    }

    // Assert
    expect(view.state.doc.toString()).toBe("Para one ^abc123\n\n[[#^abc123");
    view.destroy();
  });
});

describe("completeNote", () => {
  it("offers note titles after an opening [[", () => {
    // Arrange
    const context = contextAt("see [[Pl");

    // Act
    const result = completeNote(context, noLink, [
      "projects/Plan.md",
      "Ideas.md",
    ]);

    // Assert
    expect(result?.from).toBe(6);
    expect(
      result?.options.map((option) => [option.label, option.detail]),
    ).toEqual([
      ["Plan", "projects"],
      ["Ideas", undefined],
    ]);
  });

  it("offers every file, with its extension, after an opening ![[", () => {
    // Arrange
    const context = contextAt("see ![[Pl");

    // Act
    const result = completeNote(
      context,
      noLink,
      ["Plan.md"],
      ["Plan.md", "assets/plano.png"],
    );

    // Assert
    expect(result?.options.map((option) => option.label)).toEqual([
      "Plan",
      "plano.png",
    ]);
  });

  it("offers nothing outside a wikilink", () => {
    // Arrange
    const context = contextAt("plain text");

    // Act
    const result = completeNote(context, noLink, ["Plan.md"]);

    // Assert
    expect(result).toBeNull();
  });

  it("replaces the typed link with the one the core writes", async () => {
    // Arrange
    const view = new EditorView({
      state: EditorState.create({ doc: "see [[Pl and more" }),
    });
    const link = vi.fn(async () => "[Plan](projects/Plan.md)");
    const [option] =
      completeNote(contextAt("see [[Pl"), link, ["projects/Plan.md"])
        ?.options ?? [];

    // Act
    if (option && typeof option.apply === "function") {
      option.apply(view, option, 6, 8);
    }
    await waitFor(() => expect(link).toHaveBeenCalled());
    await Promise.resolve();

    // Assert
    expect(link).toHaveBeenCalledWith("projects/Plan.md", false);
    expect(view.state.doc.toString()).toBe(
      "see [Plan](projects/Plan.md) and more",
    );
    expect(view.state.selection.main.head).toBe(28);
    view.destroy();
  });

  it("replaces an already closed link and its embed mark", async () => {
    // Arrange
    const view = new EditorView({
      state: EditorState.create({ doc: "see ![[pl]]" }),
    });
    const link = vi.fn(async () => "![[assets/plano.png]]");
    const [option] =
      completeNote(contextAt("see ![[pl"), link, [], ["assets/plano.png"])
        ?.options ?? [];

    // Act
    if (option && typeof option.apply === "function") {
      option.apply(view, option, 7, 9);
    }
    await waitFor(() =>
      expect(view.state.doc.toString()).toBe("see ![[assets/plano.png]]"),
    );

    // Assert
    expect(link).toHaveBeenCalledWith("assets/plano.png", true);
  });
});

async function noLink(): Promise<string> {
  return "";
}

function contextAt(text: string): CompletionContext {
  return new CompletionContext(
    EditorState.create({ doc: text }),
    text.length,
    false,
  );
}
