import { ensureSyntaxTree } from "@codemirror/language";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { EditorSelection, EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { hiddenSyntax } from "./livePreview";

function stateOf(doc: string, cursor: number) {
  const state = EditorState.create({
    doc,
    selection: EditorSelection.cursor(cursor),
    extensions: markdown({ base: markdownLanguage }),
  });
  ensureSyntaxTree(state, doc.length, 5000);
  return state;
}

function slices(doc: string, ranges: { from: number; to: number }[]) {
  return ranges.map(({ from, to }) => doc.slice(from, to));
}

describe("live preview", () => {
  it("hides Markdown syntax outside the line being edited", () => {
    // Arrange
    const doc =
      "# Title\n**bold**, *it*, ~~old~~ and `code`\n[site](https://example.com) [[Plan|the plan]] [[Ideas]]\n";
    const state = stateOf(doc, doc.length);

    // Act
    const { hidden, links } = hiddenSyntax(state);

    // Assert
    expect(slices(doc, hidden).sort()).toEqual(
      [
        "# ",
        "**",
        "**",
        "*",
        "*",
        "~~",
        "~~",
        "`",
        "`",
        "[",
        "](https://example.com)",
        "[[Plan|",
        "]]",
        "[[",
        "]]",
      ].sort(),
    );
    expect(slices(doc, links)).toEqual(["site", "the plan", "Ideas"]);
  });

  it("shows the syntax of the line being edited and of code", () => {
    // Arrange
    const doc = "# Title\n```\n**not bold** [[Plan]]\n```\n";
    const state = stateOf(doc, 3);

    // Act
    const { hidden, links } = hiddenSyntax(state);

    // Assert
    expect(hidden).toEqual([]);
    expect(links).toEqual([]);
  });
});
