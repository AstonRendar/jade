import type {
  CompletionContext,
  CompletionResult,
} from "@codemirror/autocomplete";
import { syntaxTree } from "@codemirror/language";
import type { EditorState } from "@codemirror/state";
import {
  Decoration,
  MatchDecorator,
  ViewPlugin,
  type DecorationSet,
  type EditorView,
  type ViewUpdate,
} from "@codemirror/view";

const TAG = /(?<=^|\s)#[\p{L}\p{N}_\-/]+/gu;
const TAG_BEFORE = /(?<=^|\s)#[\p{L}\p{N}_\-/]+$/u;
const CODE = /Code|URL|Comment/;

function tagName(match: string): string | null {
  const name = match.slice(1).replace(/\/+$/, "");
  return name === "" || /^[\d/]+$/.test(name) ? null : name;
}

export function inCode(state: EditorState, at: number): boolean {
  for (
    let node: ReturnType<typeof syntaxTree>["topNode"] | null = syntaxTree(
      state,
    ).resolveInner(at, 1);
    node;
    node = node.parent
  ) {
    if (CODE.test(node.name)) {
      return true;
    }
  }
  return false;
}

export function tagAt(state: EditorState, position: number): string | null {
  const line = state.doc.lineAt(position);
  for (const match of line.text.matchAll(TAG)) {
    const from = line.from + match.index;
    const name = tagName(match[0]);
    if (
      name &&
      position >= from &&
      position <= from + name.length + 1 &&
      !inCode(state, from)
    ) {
      return name;
    }
  }
  return null;
}

export function completeTag(
  context: CompletionContext,
  tags: string[],
): CompletionResult | null {
  const match = context.matchBefore(TAG_BEFORE);
  if (!match || inCode(context.state, match.from)) {
    return null;
  }
  return {
    from: match.from + 1,
    validFor: /^[\p{L}\p{N}_\-/]*$/u,
    options: tags.map((name) => ({ label: name })),
  };
}

const tagDecorator = new MatchDecorator({
  regexp: TAG,
  decorate: (add, from, _to, match, view) => {
    const name = tagName(match[0]);
    if (name && !inCode(view.state, from)) {
      add(from, from + name.length + 1, Decoration.mark({ class: "cm-tag" }));
    }
  },
});

export const tagHighlighter = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(editor: EditorView) {
      this.decorations = tagDecorator.createDeco(editor);
    }
    update(update: ViewUpdate) {
      this.decorations = tagDecorator.updateDeco(update, this.decorations);
    }
  },
  { decorations: (plugin) => plugin.decorations },
);
