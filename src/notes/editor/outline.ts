const FENCE = /^\s*(```|~~~)/;
const HEADING = /^(#{1,6})\s+(.+?)\s*#*\s*$/;
const LINK = /!?\[\[([^\]\n]+)\]\]/g;
const INLINE_CODE = /`[^`\n]*`/g;

export type Heading = { level: number; text: string; line: number };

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
