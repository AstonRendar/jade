export type Pane = {
  id: number;
  tabs: string[];
  selected: string | null;
  stacked: boolean;
};

export type SplitDirection = "row" | "column";

let lastId = 0;

export function newPane(
  tabs: string[] = [],
  selected: string | null = null,
  stacked = false,
): Pane {
  lastId += 1;
  return { id: lastId, tabs, selected, stacked };
}

/** The editor showing `path` in `pane`: one per pane, or one per tab when its tabs are stacked. */
export function editorKey(pane: Pane, path = pane.selected): string {
  return pane.stacked ? `${pane.id}/${path ?? ""}` : `${pane.id}`;
}

export function insertTab(pane: Pane, path: string, before: string | null) {
  return movedTab(
    { ...pane, tabs: [...pane.tabs, path], selected: path },
    path,
    before,
  );
}

export function selectIn(pane: Pane, path: string): Pane {
  return {
    ...pane,
    selected: path,
    tabs: pane.tabs.includes(path)
      ? pane.tabs
      : replaceTab(pane.tabs, pane.selected, path),
  };
}

export function openTabIn(pane: Pane, path: string): Pane {
  return {
    ...pane,
    selected: path,
    tabs: pane.tabs.includes(path)
      ? pane.tabs
      : insertAfter(pane.tabs, pane.selected, path),
  };
}

export function withoutTabs(
  pane: Pane,
  closed: (tab: string) => boolean,
): Pane {
  const remaining = pane.tabs.filter((tab) => !closed(tab));
  if (pane.selected === null || !closed(pane.selected)) {
    return { ...pane, tabs: remaining };
  }
  const index = pane.tabs.indexOf(pane.selected);
  return {
    ...pane,
    tabs: remaining,
    selected: remaining[Math.min(index, remaining.length - 1)] ?? null,
  };
}

export function movedTab(pane: Pane, path: string, before: string | null) {
  const rest = pane.tabs.filter((tab) => tab !== path);
  const index = before === null ? -1 : rest.indexOf(before);
  return {
    ...pane,
    tabs:
      index === -1
        ? [...rest, path]
        : [...rest.slice(0, index), path, ...rest.slice(index)],
  };
}

export function renamedIn(pane: Pane, from: string, to: string): Pane {
  const tabs = pane.tabs.map((tab) => moved(tab, from, to));
  return {
    ...pane,
    tabs: tabs.filter((tab, index) => tabs.indexOf(tab) === index),
    selected: pane.selected === null ? null : moved(pane.selected, from, to),
  };
}

function replaceTab(
  tabs: string[],
  current: string | null,
  path: string,
): string[] {
  const index = current === null ? -1 : tabs.indexOf(current);
  if (index === -1) {
    return [...tabs, path];
  }
  return tabs.map((tab, at) => (at === index ? path : tab));
}

function insertAfter(
  tabs: string[],
  current: string | null,
  path: string,
): string[] {
  const index = current === null ? tabs.length - 1 : tabs.indexOf(current);
  return [...tabs.slice(0, index + 1), path, ...tabs.slice(index + 1)];
}

function moved(path: string, from: string, to: string): string {
  if (path === from) {
    return to;
  }
  return path.startsWith(`${from}/`) ? `${to}${path.slice(from.length)}` : path;
}
