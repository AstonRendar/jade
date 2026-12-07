export type Hunk =
  | { kind: "same"; lines: string[] }
  | { kind: "change"; ours: string[]; theirs: string[] };

export type Choice = "ours" | "theirs" | "both";

const CONFLICT_COPY =
  / \(conflict \d{4}-\d{2}-\d{2} \d{4}(?: \d+)?\)(\.[^./]+)$/;

export function conflictOriginal(path: string): string | null {
  const match = CONFLICT_COPY.exec(path);
  return match ? path.slice(0, match.index) + (match[1] ?? "") : null;
}

export function diffLines(ours: string, theirs: string): Hunk[] {
  const a = ours.split("\n");
  const b = theirs.split("\n");
  const width = b.length + 1;
  const table = new Int32Array((a.length + 1) * width);
  const common = (i: number, j: number) => table[i * width + j] ?? 0;
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      table[i * width + j] =
        a[i] === b[j]
          ? common(i + 1, j + 1) + 1
          : Math.max(common(i + 1, j), common(i, j + 1));
    }
  }
  const hunks: Hunk[] = [];
  const same = (line: string) => {
    const last = hunks[hunks.length - 1];
    if (last?.kind === "same") {
      last.lines.push(line);
    } else {
      hunks.push({ kind: "same", lines: [line] });
    }
  };
  const change = (side: "ours" | "theirs", line: string) => {
    let last = hunks[hunks.length - 1];
    if (last?.kind !== "change") {
      last = { kind: "change", ours: [], theirs: [] };
      hunks.push(last);
    }
    last[side].push(line);
  };
  let i = 0;
  let j = 0;
  while (i < a.length || j < b.length) {
    const left = a[i] ?? "";
    const right = b[j] ?? "";
    if (i < a.length && j < b.length && left === right) {
      same(left);
      i++;
      j++;
    } else if (
      j >= b.length ||
      (i < a.length && common(i + 1, j) >= common(i, j + 1))
    ) {
      change("ours", left);
      i++;
    } else {
      change("theirs", right);
      j++;
    }
  }
  return hunks;
}

export function mergeHunks(hunks: Hunk[], choices: Choice[]): string {
  let change = 0;
  return hunks
    .flatMap((hunk) => {
      if (hunk.kind === "same") {
        return hunk.lines;
      }
      const choice = choices[change++] ?? "ours";
      if (choice === "both") {
        return [...hunk.ours, ...hunk.theirs];
      }
      return choice === "ours" ? hunk.ours : hunk.theirs;
    })
    .join("\n");
}
