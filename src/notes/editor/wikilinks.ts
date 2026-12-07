import type {
  Completion,
  CompletionContext,
  CompletionResult,
} from "@codemirror/autocomplete";

import { blockIdsOf, bodyOf, headingsOf } from "./outline";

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
): Promise<CompletionResult | null> {
  const match = context.matchBefore(OPEN_SUBPATH);
  const groups = match && OPEN_SUBPATH.exec(match.text);
  if (!match || !groups) {
    return null;
  }
  const block = groups[2] === "^";
  const content = await read((groups[1] ?? "").trim());
  if (content === null) {
    return null;
  }
  const body = bodyOf(content);
  const labels = block
    ? blockIdsOf(body)
    : headingsOf(body).map((heading) => heading.text);
  return {
    from: match.from + match.text.lastIndexOf(block ? "^" : "#") + 1,
    validFor: /^[^\]\n|#^]*$/,
    options: labels.map((label) => ({ label })),
  };
}

export function completeNote(
  context: CompletionContext,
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
    options: (embed ? files : notes).map(noteOption),
  };
}

function noteOption(path: string): Completion {
  const title = path.slice(path.lastIndexOf("/") + 1).replace(/\.md$/i, "");
  const folder = path.includes("/")
    ? path.slice(0, path.lastIndexOf("/"))
    : undefined;
  return {
    label: title,
    detail: folder,
    apply: (editor, _completion, from, to) => {
      const closed = editor.state.sliceDoc(to, to + 2) === "]]";
      const insert = closed ? title : `${title}]]`;
      editor.dispatch({
        changes: { from, to, insert },
        selection: { anchor: from + insert.length + (closed ? 2 : 0) },
      });
    },
  };
}
