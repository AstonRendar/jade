import { EditorSelection, EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import {
  addColumn,
  addRow,
  alignColumn,
  deleteColumn,
  deleteRow,
  formatTable,
  insertTable,
  nextCell,
  parseTable,
  previousCell,
} from "./tables";

const TABLE = "| a | b |\n| --- | --- |\n| 1 | 2 |";

function editor(doc: string, cursor: number): EditorView {
  return new EditorView({
    state: EditorState.create({
      doc,
      selection: EditorSelection.cursor(cursor),
    }),
  });
}

function cursorLine(view: EditorView): string {
  const head = view.state.selection.main.head;
  const line = view.state.doc.lineAt(head);
  return `${line.number}:${head - line.from}`;
}

describe("tables", () => {
  it("formats a table, padding the cells to their column and alignment", () => {
    // Arrange
    const table = parseTable(["|a|b|c|", "|-|:-:|--:|", "|long cell|x|"]);

    // Act
    const lines = table && formatTable(table);

    // Assert
    expect(lines).toEqual([
      "| a         |  b  |   c |",
      "| --------- | :-: | --: |",
      "| long cell |  x  |     |",
    ]);
  });

  it("keeps escaped pipes inside a cell", () => {
    // Arrange
    // Act
    const table = parseTable(["| a \\| b | c |", "| --- | --- |"]);

    // Assert
    expect(table?.rows).toEqual([["a \\| b", "c"]]);
  });

  it("moves to the next cell with Tab, adding a row after the last one", () => {
    // Arrange
    const view = editor(`${TABLE}\n\nafter`, TABLE.length - 2);

    // Act
    const moved = nextCell(view);

    // Assert
    expect(moved).toBe(true);
    expect(view.state.doc.toString()).toBe(
      "| a   | b   |\n| --- | --- |\n| 1   | 2   |\n|     |     |\n\nafter",
    );
    expect(cursorLine(view)).toBe("4:2");
    view.destroy();
  });

  it("moves back a cell with Shift-Tab and ignores Tab outside tables", () => {
    // Arrange
    const view = editor(`${TABLE}\ntext`, TABLE.length - 2);
    const outside = editor("plain text", 3);

    // Act
    previousCell(view);
    const ignored = nextCell(outside);

    // Assert
    expect(cursorLine(view)).toBe("3:2");
    expect(ignored).toBe(false);
    view.destroy();
    outside.destroy();
  });

  it("adds and deletes rows and columns and aligns the column under the cursor", () => {
    // Arrange
    const view = editor(TABLE, 2);

    // Act
    addColumn(view);
    addRow(view);
    alignColumn("right")(view);
    const grown = view.state.doc.toString();
    deleteColumn(view);
    deleteRow(view);

    // Assert
    expect(grown).toBe(
      "| a   |     | b   |\n| --- | --: | --- |\n|     |     |     |\n| 1   |     | 2   |",
    );
    expect(view.state.doc.toString()).toBe(
      "| a   | b   |\n| --- | --- |\n| 1   | 2   |",
    );
    view.destroy();
  });

  it("inserts an empty table at the cursor", () => {
    // Arrange
    const view = editor("intro\n", 6);

    // Act
    insertTable(view);

    // Assert
    expect(view.state.doc.toString()).toBe(
      "intro\n|     |     |\n| --- | --- |\n|     |     |",
    );
    expect(cursorLine(view)).toBe("2:2");
    view.destroy();
  });
});
