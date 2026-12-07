import {
  codeFolding,
  ensureSyntaxTree,
  foldable,
  foldedRanges,
  foldEffect,
  foldGutter,
  foldKeymap,
  unfoldEffect,
} from "@codemirror/language";
import type { EditorState, Transaction } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";

const PARSE_BUDGET_MS = 200;

function marker(open: boolean): HTMLElement {
  const element = document.createElement("span");
  element.className = "cm-fold-marker";
  element.textContent = open ? "▾" : "▸";
  return element;
}

export const folding = [
  codeFolding({ placeholderText: "…" }),
  foldGutter({ markerDOM: marker }),
  keymap.of(foldKeymap),
];

export function foldedLines(state: EditorState): number[] {
  const lines: number[] = [];
  foldedRanges(state).between(0, state.doc.length, (from) => {
    lines.push(state.doc.lineAt(from).number);
  });
  return lines;
}

export function changesFolds(transaction: Transaction): boolean {
  return transaction.effects.some(
    (effect) => effect.is(foldEffect) || effect.is(unfoldEffect),
  );
}

export function restoreFolds(view: EditorView, lines: number[]): void {
  const { state } = view;
  ensureSyntaxTree(state, state.doc.length, PARSE_BUDGET_MS);
  const effects = lines
    .filter((number) => number <= state.doc.lines)
    .flatMap((number) => {
      const line = state.doc.line(number);
      const range = foldable(state, line.from, line.to);
      return range ? [foldEffect.of(range)] : [];
    });
  if (effects.length > 0) {
    view.dispatch({ effects });
  }
}
