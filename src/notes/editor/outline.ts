const FENCE = /^\s*(```|~~~)/;
const HEADING = /^(#{1,6})\s+(.+?)\s*#*\s*$/;
const LINK = /!?\[\[([^\]\n]+)\]\]/g;
const INLINE_CODE = /`[^`\n]*`/g;
const FOOTNOTE = /^\[\^([^\]\s]+)\]:\s*(.*)$/;
const INLINE_FOOTNOTE = /\^\[([^\]]+)\]/g;

export type Heading = { level: number; text: string; line: number };
export type Footnote = { label: string | null; text: string; line: number };
export type Block = { line: number; text: string; id: string | null };

const LIST_ITEM = /^\s*([-*+]|\d+[.)])\s+(?:\[.\]\s+)?/;
const BLOCK_ID = /\s\^([\w-]+)[ \t]*$/;

export function bodyOf(content: string): string {
  const match = /^---\r?\n[\s\S]*?\r?\n---\r?\n/.exec(content);
  return match ? content.slice(match[0].length) : content;
}

export function headingsOf(body: string): Heading[] {
  const headings: Heading[] = [];
  let inFence = false;
  body.split("\n").forEach((text, index) => {
    if (FENCE.test(text)) {
      inFence = !inFence;
      return;
    }
    const match = inFence ? null : HEADING.exec(text);
    if (match?.[1] && match[2]) {
      headings.push({
        level: match[1].length,
        text: match[2],
        line: index + 1,
      });
    }
  });
  return headings;
}

export function moveSection(
  content: string,
  from: number,
  to: number,
  place: "before" | "after",
): string {
  const offset = content.length - bodyOf(content).length;
  const body = content.slice(offset);
  const headings = headingsOf(body);
  const source = sectionOf(headings, from, body);
  const target = sectionOf(headings, to, body);
  if (
    !source ||
    !target ||
    (target.start >= source.start && target.start < source.end)
  ) {
    return content;
  }
  const lines = body.split("\n");
  const finalNewline = lines.at(-1) === "";
  if (finalNewline) {
    lines.pop();
  }
  const section = lines.slice(source.start, source.end);
  const at = place === "before" ? target.start : target.end;
  const insertAt = at > source.start ? at - section.length : at;
  lines.splice(source.start, section.length);
  lines.splice(insertAt, 0, ...section);
  return (
    content.slice(0, offset) + lines.join("\n") + (finalNewline ? "\n" : "")
  );
}

function sectionOf(
  headings: Heading[],
  index: number,
  body: string,
): { start: number; end: number } | null {
  const heading = headings[index];
  if (!heading) {
    return null;
  }
  const next = headings
    .slice(index + 1)
    .find((candidate) => candidate.level <= heading.level);
  const lineCount = body.split("\n").length - (body.endsWith("\n") ? 1 : 0);
  return { start: heading.line - 1, end: next ? next.line - 1 : lineCount };
}

export function footnotesOf(body: string): Footnote[] {
  const defined: Footnote[] = [];
  const inline: Footnote[] = [];
  let inFence = false;
  body.split("\n").forEach((text, index) => {
    if (FENCE.test(text)) {
      inFence = !inFence;
      return;
    }
    if (inFence) {
      return;
    }
    const definition = FOOTNOTE.exec(text);
    if (definition?.[1] !== undefined) {
      defined.push({
        label: definition[1],
        text: definition[2] ?? "",
        line: index + 1,
      });
    }
    for (const match of text
      .replace(INLINE_CODE, "")
      .matchAll(INLINE_FOOTNOTE)) {
      inline.push({ label: null, text: match[1] ?? "", line: index + 1 });
    }
  });
  return [...defined, ...inline];
}

export function embeddedPart(
  body: string,
  subpath: string | undefined,
): string | null {
  if (!subpath) {
    return body;
  }
  const lines = body.split("\n");
  if (subpath.startsWith("^")) {
    return blockOf(lines, subpath.slice(1));
  }
  const headings = headingsOf(body);
  const wanted = subpath.trim().toLocaleLowerCase();
  const index = headings.findIndex(
    (heading) => heading.text.toLocaleLowerCase() === wanted,
  );
  const section = sectionOf(headings, index, body);
  return section
    ? lines.slice(section.start, section.end).join("\n").trimEnd()
    : null;
}

function blockOf(lines: string[], id: string): string | null {
  const marker = ` ^${id}`;
  const at = lines.findIndex(
    (line) => line.trimEnd() === `^${id}` || line.trimEnd().endsWith(marker),
  );
  if (at < 0) {
    return null;
  }
  const line = lines[at]?.trimEnd() ?? "";
  if (line !== `^${id}`) {
    const text = line.slice(0, -marker.length);
    if (/^\s*([-*+]|\d+[.)])\s/.test(text)) {
      return text;
    }
    return [...paragraphBefore(lines, at), text].join("\n");
  }
  let end = at;
  while (end > 0 && lines[end - 1]?.trim() === "") {
    end -= 1;
  }
  const start = paragraphStart(lines, end);
  return lines.slice(start, end).join("\n");
}

function paragraphBefore(lines: string[], at: number): string[] {
  return lines.slice(paragraphStart(lines, at), at);
}

function paragraphStart(lines: string[], end: number): number {
  let start = end;
  while (
    start > 0 &&
    lines[start - 1]?.trim() !== "" &&
    !HEADING.test(lines[start - 1] ?? "")
  ) {
    start -= 1;
  }
  return start;
}

export function blocksOf(body: string): Block[] {
  const blocks: Block[] = [];
  let open: string[] = [];
  let inFence = false;
  const close = (line: number) => {
    if (open.length > 0) {
      const joined = open.join(" ");
      const id = BLOCK_ID.exec(joined)?.[1] ?? null;
      blocks.push({ line, text: joined.replace(BLOCK_ID, "").trim(), id });
      open = [];
    }
  };
  body.split("\n").forEach((text, index) => {
    if (FENCE.test(text)) {
      close(index - 1);
      inFence = !inFence;
      return;
    }
    if (inFence) {
      return;
    }
    if (text.trim() === "" || HEADING.test(text)) {
      close(index - 1);
      return;
    }
    if (LIST_ITEM.test(text)) {
      close(index - 1);
      open = [text.replace(LIST_ITEM, "").trim()];
      close(index);
      return;
    }
    open.push(text.trim());
  });
  close(body.split("\n").length - 1);
  return blocks;
}

export function withBlockId(
  content: string,
  bodyLine: number,
  id: string,
): string {
  const lines = content.split("\n");
  const at = lines.length - bodyOf(content).split("\n").length + bodyLine;
  lines[at] = `${lines[at]?.trimEnd() ?? ""} ^${id}`;
  return lines.join("\n");
}

export function subpathLine(
  body: string,
  subpath: string,
): { line: number; heading: number } | null {
  if (subpath.startsWith("^")) {
    const id = subpath.slice(1);
    const index = body.split("\n").findIndex((line) => {
      const trimmed = line.trimEnd();
      return trimmed === `^${id}` || trimmed.endsWith(` ^${id}`);
    });
    return index < 0 ? null : { line: index + 1, heading: -1 };
  }
  const wanted = subpath.trim().toLocaleLowerCase();
  const headings = headingsOf(body);
  const heading = headings.findIndex(
    (candidate) => candidate.text.toLocaleLowerCase() === wanted,
  );
  const found = headings[heading];
  return found ? { line: found.line, heading } : null;
}

export function linkTargetsOf(body: string): string[] {
  const targets: string[] = [];
  let inFence = false;
  for (const line of body.split("\n")) {
    if (FENCE.test(line)) {
      inFence = !inFence;
      continue;
    }
    if (inFence) {
      continue;
    }
    for (const match of line.replace(INLINE_CODE, "").matchAll(LINK)) {
      const target = (match[1] ?? "").split("|")[0]?.split("#")[0]?.trim();
      if (target && !targets.includes(target)) {
        targets.push(target);
      }
    }
  }
  return targets;
}

export function countWords(body: string): {
  words: number;
  characters: number;
} {
  const words = body.match(/[\p{L}\p{N}][\p{L}\p{N}'’_-]*/gu) ?? [];
  return { words: words.length, characters: body.length };
}
