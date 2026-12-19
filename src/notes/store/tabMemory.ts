import type { Pane, SplitDirection } from "./panes";

const PREFIX = "jade:tabs:";

let remembering = true;

/** Pop-out windows start empty and leave the main window's remembered tabs alone. */
export function stopRememberingLayout(): void {
  remembering = false;
}

export type Layout = {
  panes: Omit<Pane, "id">[];
  active: number;
  direction: SplitDirection;
};

export function readLayout(vault: string): Layout {
  if (!remembering) {
    return { panes: [], active: 0, direction: "row" };
  }
  const stored: unknown = JSON.parse(
    localStorage.getItem(`${PREFIX}${vault}`) ?? "null",
  );
  const { panes, active, direction } =
    typeof stored === "object" && stored !== null
      ? (stored as Partial<Record<string, unknown>>)
      : {};
  return {
    panes: Array.isArray(panes) ? panes.map(paneOf) : [],
    active: typeof active === "number" ? active : 0,
    direction: direction === "column" ? "column" : "row",
  };
}

export function writeLayout(vault: string, layout: Layout): void {
  if (!remembering) {
    return;
  }
  localStorage.setItem(`${PREFIX}${vault}`, JSON.stringify(layout));
}

function paneOf(stored: unknown): Omit<Pane, "id"> {
  const { tabs, selected, stacked } =
    typeof stored === "object" && stored !== null
      ? (stored as Partial<Record<string, unknown>>)
      : {};
  return {
    tabs: Array.isArray(tabs)
      ? tabs.filter((tab): tab is string => typeof tab === "string")
      : [],
    selected: typeof selected === "string" ? selected : null,
    stacked: stacked === true,
  };
}
