import type {
  Completion,
  CompletionContext,
  CompletionResult,
} from "@codemirror/autocomplete";

import {
  blocksOf,
  bodyOf,
  headingsOf,
  withBlockId,
  type Block,
} from "./outline";

export const WIKILINK = /\[\[([^\]\n]+)\]\]/g;
const OPEN_WIKILINK = /\[\[[^\]\n|#]*$/;
const OPEN_SUBPATH = /\[\[([^\]\n|#]*)#(\^?)[^\]\n|#^]*$/;

export function wikilinkAt(text: string, offset: number): string | null {
  const reference = wikilinkReferenceAt(text, offset);
  return reference?.split("#")[0]?.trim() || null;
}

export function wikilinkReferenceAt(
  text: string,
  offset: number,
): string | null {
  for (const match of text.matchAll(WIKILINK)) {
    const start = match.index;
    if (offset >= start && offset <= start + match[0].length) {
      return (match[1] ?? "").split("|")[0]?.trim() || null;
    }
  }
  return null;
}

export async function completeSubpath(
  context: CompletionContext,
  read: (target: string) => Promise<string | null>,
  write: (target: string, content: string) => Promise<void> = async () => {},
  newId: () => string = randomBlockId,
): Promise<CompletionResult | null> {
  const match = context.matchBefore(OPEN_SUBPATH);
  const groups = match && OPEN_SUBPATH.exec(match.text);
  if (!match || !groups) {
    return null;
  }
  const block = groups[2] === "^";
  const target = (groups[1] ?? "").trim();
  const content =
    target === "" ? context.state.doc.toString() : await read(target);
  if (content === null) {
    return null;
  }
  const body = bodyOf(content);
  return {
    from: match.from + match.text.lastIndexOf(block ? "^" : "#") + 1,
    validFor: /^[^\]\n|#^]*$/,
    options: block
      ? blocksOf(body).map((found) =>
          blockOption(found, target, content, write, newId),
        )
      : headingsOf(body).map((heading) => ({ label: heading.text })),
  };
}

function blockOption(
  block: Block,
  target: string,
  content: string,
  write: (target: string, content: string) => Promise<void>,
  newId: () => string,
): Completion {
  if (block.id !== null) {
    return { label: block.id, detail: block.text };
  }
  return {
    label: block.text,
    apply: (editor, _completion, from, to) => {
      const id = newId();
      const changes = [{ from, to, insert: id }];
      if (target === "") {
        const offset =
          content.split("\n").length - bodyOf(content).split("\n").length;
        const line = editor.state.doc.line(offset + block.line + 1);
        const end = line.from + line.text.trimEnd().length;
        changes.push({ from: end, to: end, insert: ` ^${id}` });
      } else {
        void write(target, withBlockId(content, block.line, id));
      }
      editor.dispatch({
        changes,
        selection: { anchor: from + id.length },
      });
    },
  };
}

function randomBlockId(): string {
  return Math.random().toString(36).slice(2, 8).padEnd(6, "0");
}

export type LinkWriter = (target: string, embed: boolean) => Promise<string>;

export function completeNote(
  context: CompletionContext,
  link: LinkWriter,
  notes: string[],
  files: string[] = notes,
): CompletionResult | null {
  const match = context.matchBefore(OPEN_WIKILINK);
  if (!match) {
    return null;
  }
  const embed = context.state.sliceDoc(match.from - 1, match.from) === "!";
  return {
    from: match.from + 2,
    validFor: /^[^\]\n|#]*$/,
    options: (embed ? files : notes).map((path) =>
      noteOption(path, embed, link),
    ),
  };
}

function noteOption(
  path: string,
  embed: boolean,
  link: LinkWriter,
): Completion {
  const title = path.slice(path.lastIndexOf("/") + 1).replace(/\.md$/i, "");
  const folder = path.includes("/")
    ? path.slice(0, path.lastIndexOf("/"))
    : undefined;
  return {
    label: title,
    detail: folder,
    apply: (editor, _completion, from, to) => {
      const start = from - (embed ? 3 : 2);
      const end = editor.state.sliceDoc(to, to + 2) === "]]" ? to + 2 : to;
      const typed = editor.state.sliceDoc(start, end);
      void link(path, embed).then((text) => {
        if (editor.state.sliceDoc(start, end) !== typed) {
          return;
        }
        editor.dispatch({
          changes: { from: start, to: end, insert: text },
          selection: { anchor: start + text.length },
        });
      });
    },
  };
}
