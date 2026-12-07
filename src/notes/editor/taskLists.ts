import { syntaxTree } from "@codemirror/language";
import { RangeSetBuilder } from "@codemirror/state";
import {
  Decoration,
  EditorView,
  ViewPlugin,
  WidgetType,
  type DecorationSet,
  type ViewUpdate,
} from "@codemirror/view";

const TASK = /^((?:\s*>)*\s*(?:[-*+]|\d+[.)])\s+\[)([ xX])(?=\])/;
const LIST_ITEM = /^(?:\s*>)*\s*(?:[-*+]|\d+[.)])\s+/;

export function flipTask(line: string): string {
  const match = TASK.exec(line);
  if (!match) {
    return line;
  }
  const at = match[1]?.length ?? 0;
  return (
    line.slice(0, at) + (match[2] === " " ? "x" : " ") + line.slice(at + 1)
  );
}

export function toggleTask(line: string): string {
  if (TASK.test(line)) {
    return flipTask(line);
  }
  const bullet = LIST_ITEM.exec(line)?.[0];
  if (bullet !== undefined) {
    return `${bullet}[ ] ${line.slice(bullet.length)}`;
  }
  const indent = /^\s*/.exec(line)?.[0] ?? "";
  return `${indent}- [ ] ${line.slice(indent.length)}`;
}

export function toggleTasks(view: EditorView): boolean {
  const { state } = view;
  const lines = new Set<number>();
  for (const range of state.selection.ranges) {
    const last = state.doc.lineAt(range.to).number;
    for (
      let number = state.doc.lineAt(range.from).number;
      number <= last;
      number++
    ) {
      lines.add(number);
    }
  }
  view.dispatch({
    changes: [...lines].map((number) => {
      const line = state.doc.line(number);
      return { from: line.from, to: line.to, insert: toggleTask(line.text) };
    }),
  });
  return true;
}

class CheckboxWidget extends WidgetType {
  constructor(readonly checked: boolean) {
    super();
  }

  eq(other: CheckboxWidget): boolean {
    return other.checked === this.checked;
  }

  toDOM(view: EditorView): HTMLElement {
    const box = document.createElement("input");
    box.type = "checkbox";
    box.className = "cm-task";
    box.checked = this.checked;
    box.addEventListener("mousedown", (event) => {
      event.preventDefault();
      const at = view.posAtDOM(box) + 1;
      view.dispatch({
        changes: { from: at, to: at + 1, insert: this.checked ? " " : "x" },
      });
    });
    return box;
  }
}

type Decorations = { markers: DecorationSet; done: DecorationSet };

function decorate(view: EditorView): Decorations {
  const markers = new RangeSetBuilder<Decoration>();
  const done = new RangeSetBuilder<Decoration>();
  for (const { from, to } of view.visibleRanges) {
    syntaxTree(view.state).iterate({
      from,
      to,
      enter: (node) => {
        if (node.name !== "TaskMarker") {
          return;
        }
        const checked = view.state.sliceDoc(node.from + 1, node.to - 1) !== " ";
        markers.add(
          node.from,
          node.to,
          Decoration.replace({ widget: new CheckboxWidget(checked) }),
        );
        if (checked) {
          const line = view.state.doc.lineAt(node.from);
          done.add(
            line.from,
            line.from,
            Decoration.line({ class: "cm-task-done" }),
          );
        }
      },
    });
  }
  return { markers: markers.finish(), done: done.finish() };
}

const checkboxes = ViewPlugin.fromClass(
  class {
    decorations: Decorations;

    constructor(view: EditorView) {
      this.decorations = decorate(view);
    }

    update(update: ViewUpdate) {
      if (
        update.docChanged ||
        update.viewportChanged ||
        syntaxTree(update.state) !== syntaxTree(update.startState)
      ) {
        this.decorations = decorate(update.view);
      }
    }
  },
  {
    provide: (plugin) => [
      EditorView.decorations.of(
        (view) => view.plugin(plugin)?.decorations.markers ?? Decoration.none,
      ),
      EditorView.decorations.of(
        (view) => view.plugin(plugin)?.decorations.done ?? Decoration.none,
      ),
      EditorView.atomicRanges.of(
        (view) => view.plugin(plugin)?.decorations.markers ?? Decoration.none,
      ),
    ],
  },
);

export const taskLists = [checkboxes];
