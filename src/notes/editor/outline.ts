const FENCE = /^\s*(```|~~~)/;
const HEADING = /^(#{1,6})\s+(.+?)\s*#*\s*$/;
const LINK = /!?\[\[([^\]\n]+)\]\]/g;
const INLINE_CODE = /`[^`\n]*`/g;
const FOOTNOTE = /^\[\^([^\]\s]+)\]:\s*(.*)$/;
const INLINE_FOOTNOTE = /\^\[([^\]]+)\]/g;

export type Heading = { level: number; text: string; line: number };
export type Footnote = { label: string | null; text: string; line: number };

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
