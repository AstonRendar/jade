import katex from "katex";
import type { MarkdownIt, StateBlock, StateInline } from "markdown-it";

const BLOCK_FENCE = "$$";

export function installMath(markdown: MarkdownIt): void {
  markdown.inline.ruler.before("escape", "math_inline", inlineMath);
  markdown.block.ruler.before("fence", "math_block", blockMath, {
    alt: ["paragraph", "reference", "blockquote", "list"],
  });
  markdown.renderer.rules.math_inline = (tokens, index) => {
    const token = tokens[index];
    return render(token?.content ?? "", token?.meta?.display === true);
  };
  markdown.renderer.rules.math_block = (tokens, index) =>
    `<div class="math-block">${render(tokens[index]?.content ?? "", true)}</div>\n`;
}

function render(source: string, displayMode: boolean): string {
  return katex.renderToString(source, { displayMode, throwOnError: false });
}

function inlineMath(state: StateInline, silent: boolean): boolean {
  const { src, pos } = state;
  if (src[pos] !== "$") {
    return false;
  }
  const display = src[pos + 1] === "$";
  const marker = display ? BLOCK_FENCE : "$";
  const start = pos + marker.length;
  const end = closingMarker(src, marker, start);
  if (end === -1 || end === start) {
    return false;
  }
  const content = src.slice(start, end);
  if (!display && !isInlineMath(content, src[end + 1])) {
    return false;
  }
  if (!silent) {
    const token = state.push("math_inline", "math", 0);
    token.content = content;
    token.meta = { display };
  }
  state.pos = end + marker.length;
  return true;
}

function closingMarker(src: string, marker: string, from: number): number {
  let end = src.indexOf(marker, from);
  while (end !== -1 && src[end - 1] === "\\") {
    end = src.indexOf(marker, end + 1);
  }
  return end;
}

function isInlineMath(content: string, next: string | undefined): boolean {
  return !/^\s|\s$/.test(content) && !/\d/.test(next ?? "");
}

function blockMath(
  state: StateBlock,
  startLine: number,
  endLine: number,
  silent: boolean,
): boolean {
  const first = lineText(state, startLine);
  if (!first.startsWith(BLOCK_FENCE)) {
    return false;
  }
  const opening = first.slice(BLOCK_FENCE.length);
  let content: string;
  let last = startLine;
  if (opening.trimEnd().endsWith(BLOCK_FENCE) && opening.trim() !== "") {
    content = opening.trimEnd().slice(0, -BLOCK_FENCE.length);
  } else {
    const lines = [opening];
    do {
      last += 1;
      if (last >= endLine) {
        return false;
      }
      lines.push(lineText(state, last));
    } while (!(lines.at(-1) ?? "").trimEnd().endsWith(BLOCK_FENCE));
    const closing = (lines.pop() ?? "").trimEnd();
    lines.push(closing.slice(0, -BLOCK_FENCE.length));
    content = lines.join("\n");
  }
  if (silent) {
    return true;
  }
  const token = state.push("math_block", "math", 0);
  token.block = true;
  token.content = content.trim();
  token.map = [startLine, last + 1];
  state.line = last + 1;
  return true;
}

function lineText(state: StateBlock, line: number): string {
  const start = (state.bMarks[line] ?? 0) + (state.tShift[line] ?? 0);
  return state.src.slice(start, state.eMarks[line]);
}
