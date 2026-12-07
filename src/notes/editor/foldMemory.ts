const PREFIX = "jade:folds:";

function keyOf(vault: string, path: string): string {
  return `${PREFIX}${vault}:${path}`;
}

export function readFolds(vault: string, path: string): number[] {
  const stored = localStorage.getItem(keyOf(vault, path));
  if (stored === null) {
    return [];
  }
  const lines: unknown = JSON.parse(stored);
  return Array.isArray(lines)
    ? lines.filter((line): line is number => Number.isInteger(line))
    : [];
}

export function writeFolds(vault: string, path: string, lines: number[]): void {
  if (lines.length === 0) {
    localStorage.removeItem(keyOf(vault, path));
  } else {
    localStorage.setItem(keyOf(vault, path), JSON.stringify(lines));
  }
}
