import { CompletionContext } from "@codemirror/autocomplete";
import { markdown } from "@codemirror/lang-markdown";
import { ensureSyntaxTree } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { completeTag, tagAt } from "./tags";

function stateOf(doc: string): EditorState {
  const state = EditorState.create({ doc, extensions: [markdown()] });
  ensureSyntaxTree(state, doc.length);
  return state;
}

describe("tags in the editor", () => {
  it("finds the tag under a position but not headings, numbers or code", () => {
    // Arrange
    const doc = "# Title\nIdea #saga/norte and #2024 `#code`";
    const state = stateOf(doc);

    // Act
    const found = [
      doc.indexOf("#saga") + 3,
      doc.indexOf("norte") + 5,
      doc.indexOf("Title"),
      doc.indexOf("#2024") + 1,
      doc.indexOf("#code") + 1,
      doc.indexOf("and"),
    ].map((position) => tagAt(state, position));

    // Assert
    expect(found).toEqual(["saga/norte", "saga/norte", null, null, null, null]);
  });

  it("suggests the vault's tags after a hash outside code", () => {
    // Arrange
    const tags = ["saga", "saga/norte", "idea"];
    const complete = (doc: string) =>
      completeTag(new CompletionContext(stateOf(doc), doc.length, false), tags);

    // Act
    const typed = complete("Idea #sa");
    const inCode = complete("`#sa");
    const heading = complete("# ");

    // Assert
    expect(typed?.from).toBe(6);
    expect(typed?.options.map((option) => option.label)).toEqual(tags);
    expect(inCode).toBeNull();
    expect(heading).toBeNull();
  });
});
