import { syntaxTree } from "@codemirror/language";
import { RangeSetBuilder, type EditorState } from "@codemirror/state";
import {
  Decoration,
  ViewPlugin,
  type DecorationSet,
  type EditorView,
  type ViewUpdate,
} from "@codemirror/view";
import type { SyntaxNodeRef } from "@lezer/common";

type Range = { from: number; to: number };

const HIDDEN_MARKS = new Set([
  "EmphasisMark",
  "StrikethroughMark",
  "HeaderMark",
  "CodeMark",
]);
const CODE = new Set(["InlineCode", "FencedCode", "CodeBlock", "CodeText"]);
const WIKILINK = /(?<!!)\[\[([^\]\n|]+\|)?[^\]\n]+\]\]/g;

const hide = Decoration.replace({});
const link = Decoration.mark({ class: "cm-live-link" });

/** Obsidian's live preview: Markdown syntax is hidden except on the lines being edited. */
export const livePreview = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;

    constructor(view: EditorView) {
      this.decorations = decorate(view.state, view.visibleRanges);
    }

    update(update: ViewUpdate) {
      if (
        update.docChanged ||
        update.selectionSet ||
        update.viewportChanged ||
        syntaxTree(update.startState) !== syntaxTree(update.state)
      ) {
        this.decorations = decorate(update.state, update.view.visibleRanges);
      }
    }
  },
  { decorations: (plugin) => plugin.decorations },
);

function decorate(
  state: EditorState,
  visible: readonly Range[],
): DecorationSet {
  const { hidden, links } = hiddenSyntax(state, visible);
  const builder = new RangeSetBuilder<Decoration>();
  const ranges = [
    ...hidden.map((range) => ({ ...range, decoration: hide })),
    ...links.map((range) => ({ ...range, decoration: link })),
  ].sort((a, b) => a.from - b.from || a.to - b.to);
  for (const { from, to, decoration } of ranges) {
    builder.add(from, to, decoration);
  }
  return builder.finish();
}

/** The syntax to hide, and the link texts to style, in the given ranges of a document. */
export function hiddenSyntax(
  state: EditorState,
  visible: readonly Range[] = [{ from: 0, to: state.doc.length }],
): { hidden: Range[]; links: Range[] } {
  const editing = editedLines(state);
  const revealed = (from: number, to: number) => {
    const first = state.doc.lineAt(from).number;
    const last = state.doc.lineAt(to).number;
    return editing.some(([start, end]) => start <= last && end >= first);
  };
  const hidden: Range[] = [];
  const links: Range[] = [];
  for (const { from, to } of visible) {
    syntaxTree(state).iterate({
      from,
      to,
      enter: (node) => {
        const parent = node.node.parent;
        if (parent === null || revealed(parent.from, parent.to)) {
          return;
        }
        if (node.name === "Link") {
          hideLinkSyntax(node, hidden, links);
          return false;
        }
        if (HIDDEN_MARKS.has(node.name) && hidesMark(node, parent.name)) {
          hidden.push({ from: node.from, to: markEnd(state, node) });
        }
        return undefined;
      },
    });
    hideWikilinks(state, from, to, revealed, hidden, links);
  }
  return { hidden, links };
}

function editedLines(state: EditorState): [number, number][] {
  return state.selection.ranges.map((range) => [
    state.doc.lineAt(range.from).number,
    state.doc.lineAt(range.to).number,
  ]);
}

function hidesMark(node: SyntaxNodeRef, parent: string): boolean {
  return node.name !== "CodeMark" || parent === "InlineCode";
}

function markEnd(state: EditorState, node: SyntaxNodeRef): number {
  if (node.name !== "HeaderMark") {
    return node.to;
  }
  const rest = state.doc.sliceString(node.to, state.doc.lineAt(node.to).to);
  return node.to + (rest.length - rest.trimStart().length);
}

function hideLinkSyntax(node: SyntaxNodeRef, hidden: Range[], links: Range[]) {
  const marks: Range[] = [];
  const cursor = node.node.cursor();
  if (cursor.firstChild()) {
    do {
      if (cursor.name === "LinkMark") {
        marks.push({ from: cursor.from, to: cursor.to });
      }
    } while (cursor.nextSibling());
  }
  const [open, close] = marks;
  if (open === undefined || close === undefined || marks.length < 3) {
    return;
  }
  hidden.push({ from: open.from, to: open.to });
  links.push({ from: open.to, to: close.from });
  hidden.push({ from: close.from, to: node.to });
}

function hideWikilinks(
  state: EditorState,
  from: number,
  to: number,
  revealed: (from: number, to: number) => boolean,
  hidden: Range[],
  links: Range[],
) {
  const text = state.doc.sliceString(from, to);
  for (const match of text.matchAll(WIKILINK)) {
    const start = from + match.index;
    const end = start + match[0].length;
    if (revealed(start, end) || inCode(state, start)) {
      continue;
    }
    const textStart = start + 2 + (match[1]?.length ?? 0);
    hidden.push({ from: start, to: textStart });
    links.push({ from: textStart, to: end - 2 });
    hidden.push({ from: end - 2, to: end });
  }
}

function inCode(state: EditorState, position: number): boolean {
  for (
    let node: SyntaxNodeRef["node"] | null = syntaxTree(state).resolveInner(
      position,
      1,
    );
    node !== null;
    node = node.parent
  ) {
    if (CODE.has(node.name)) {
      return true;
    }
  }
  return false;
}
