import { EditorSelection, type EditorState } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";

export type Align = "none" | "left" | "center" | "right";
export type Table = { rows: string[][]; aligns: Align[] };

const ROW = /^\s*\|.*\|\s*$/;
const DELIMITER = /^\s*:?-+:?\s*$/;
const CELL_SEPARATOR = /(?<!\\)\|/;
const MIN_WIDTH = 3;

export function parseTable(lines: string[]): Table | null {
  const [header, delimiter, ...body] = lines.map(cellsOf);
  if (
    !header ||
    !delimiter ||
    !delimiter.every((cell) => DELIMITER.test(cell))
  ) {
    return null;
  }
  const columns = header.length;
  const fit = (cells: string[]) =>
    Array.from({ length: columns }, (_, index) => cells[index] ?? "");
  return {
    rows: [header, ...body].map(fit),
    aligns: fit(delimiter).map(alignOf),
  };
}

export function formatTable({ rows, aligns }: Table): string[] {
  const widths = aligns.map((_, column) =>
    Math.max(MIN_WIDTH, ...rows.map((row) => (row[column] ?? "").length)),
  );
  const line = (cells: string[]) => `| ${cells.join(" | ")} |`;
  const [header = [], ...body] = rows;
  return [
    line(
      header.map((cell, column) =>
        pad(cell, widths[column] ?? 0, aligns[column]),
      ),
    ),
    line(
      aligns.map((align, column) => delimiterOf(align, widths[column] ?? 0)),
    ),
    ...body.map((row) =>
      line(
        row.map((cell, column) =>
          pad(cell, widths[column] ?? 0, aligns[column]),
        ),
      ),
    ),
  ];
}

export function insertTable(view: EditorView): boolean {
  const line = view.state.doc.lineAt(view.state.selection.main.head);
  const blank = line.text.trim() === "";
  const from = blank ? line.from : line.to;
  const prefix = blank ? "" : "\n";
  const table = formatTable({
    rows: [
      ["", ""],
      ["", ""],
    ],
    aligns: ["none", "none"],
  });
  view.dispatch({
    changes: { from, to: line.to, insert: prefix + table.join("\n") },
    selection: EditorSelection.cursor(from + prefix.length + 2),
  });
  return true;
}

export const nextCell = (view: EditorView) => moveCell(view, 1);
export const previousCell = (view: EditorView) => moveCell(view, -1);

export const addRow = (view: EditorView) =>
  editTable(view, (table, row, column) => {
    const at = row + 1;
    table.rows.splice(
      at,
      0,
      table.aligns.map(() => ""),
    );
    return { row: at, column };
  });

export const addColumn = (view: EditorView) =>
  editTable(view, (table, row, column) => {
    const at = column + 1;
    table.rows.forEach((cells) => cells.splice(at, 0, ""));
    table.aligns.splice(at, 0, "none");
    return { row, column: at };
  });

export const deleteRow = (view: EditorView) =>
  editTable(view, (table, row, column) => {
    if (row === 0 || table.rows.length <= 1) {
      return null;
    }
    table.rows.splice(row, 1);
    return { row: Math.min(row, table.rows.length - 1), column };
  });

export const deleteColumn = (view: EditorView) =>
  editTable(view, (table, row, column) => {
    if (table.aligns.length <= 1) {
      return null;
    }
    table.rows.forEach((cells) => cells.splice(column, 1));
    table.aligns.splice(column, 1);
    return { row, column: Math.min(column, table.aligns.length - 1) };
  });

export const alignColumn = (align: Align) => (view: EditorView) =>
  editTable(view, (table, row, column) => {
    table.aligns[column] = align;
    return { row, column };
  });

type Cell = { row: number; column: number };
type Located = { from: number; to: number; table: Table; cell: Cell };

function moveCell(view: EditorView, step: 1 | -1): boolean {
  return editTable(view, (table, row, column) => {
    const columns = table.aligns.length;
    const index = row * columns + column + step;
    if (index < 0) {
      return { row, column };
    }
    if (index >= table.rows.length * columns) {
      table.rows.push(table.aligns.map(() => ""));
    }
    return { row: Math.floor(index / columns), column: index % columns };
  });
}

function editTable(
  view: EditorView,
  edit: (table: Table, row: number, column: number) => Cell | null,
): boolean {
  const located = locate(view.state);
  if (!located) {
    return false;
  }
  const { from, to, table, cell } = located;
  const target = edit(table, cell.row, cell.column);
  if (!target) {
    return true;
  }
  const lines = formatTable(table);
  view.dispatch({
    changes: { from, to, insert: lines.join("\n") },
    selection: EditorSelection.cursor(from + cellOffset(lines, target)),
  });
  return true;
}

function locate(state: EditorState): Located | null {
  const head = state.selection.main.head;
  const current = state.doc.lineAt(head);
  if (!ROW.test(current.text)) {
    return null;
  }
  let first = current.number;
  while (first > 1 && ROW.test(state.doc.line(first - 1).text)) {
    first -= 1;
  }
  let last = current.number;
  while (last < state.doc.lines && ROW.test(state.doc.line(last + 1).text)) {
    last += 1;
  }
  const lines = [];
  for (let number = first; number <= last; number++) {
    lines.push(state.doc.line(number).text);
  }
  const table = parseTable(lines);
  if (!table) {
    return null;
  }
  const index = current.number - first;
  const before = current.text.slice(0, head - current.from);
  const column = Math.min(
    Math.max(before.split(CELL_SEPARATOR).length - 2, 0),
    table.aligns.length - 1,
  );
  return {
    from: state.doc.line(first).from,
    to: state.doc.line(last).to,
    table,
    cell: { row: index <= 1 ? 0 : index - 1, column },
  };
}

function cellOffset(lines: string[], { row, column }: Cell): number {
  const lineIndex = row === 0 ? 0 : row + 1;
  const before = lines
    .slice(0, lineIndex)
    .reduce((total, line) => total + line.length + 1, 0);
  const line = lines[lineIndex] ?? "";
  const cells = line.split(CELL_SEPARATOR).slice(1, column + 1);
  return before + 2 + cells.reduce((total, cell) => total + cell.length + 1, 0);
}

function cellsOf(line: string): string[] {
  const trimmed = line
    .trim()
    .replace(/^\|/, "")
    .replace(/(?<!\\)\|$/, "");
  return trimmed.split(CELL_SEPARATOR).map((cell) => cell.trim());
}

function alignOf(cell: string): Align {
  const left = cell.startsWith(":");
  const right = cell.endsWith(":");
  if (left && right) {
    return "center";
  }
  if (right) {
    return "right";
  }
  return left ? "left" : "none";
}

function delimiterOf(align: Align, width: number): string {
  switch (align) {
    case "left":
      return `:${"-".repeat(width - 1)}`;
    case "right":
      return `${"-".repeat(width - 1)}:`;
    case "center":
      return `:${"-".repeat(width - 2)}:`;
    default:
      return "-".repeat(width);
  }
}

function pad(cell: string, width: number, align: Align = "none"): string {
  const space = width - cell.length;
  if (align === "right") {
    return " ".repeat(space) + cell;
  }
  if (align === "center") {
    const left = Math.floor(space / 2);
    return " ".repeat(left) + cell + " ".repeat(space - left);
  }
  return cell + " ".repeat(space);
}
