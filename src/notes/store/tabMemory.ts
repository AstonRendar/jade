const PREFIX = "jade:tabs:";

export type OpenTabs = { tabs: string[]; selected: string | null };

export function readTabs(vault: string): OpenTabs {
  const stored: unknown = JSON.parse(
    localStorage.getItem(`${PREFIX}${vault}`) ?? "null",
  );
  if (typeof stored !== "object" || stored === null) {
    return { tabs: [], selected: null };
  }
  const { tabs, selected } = stored as Partial<Record<string, unknown>>;
  return {
    tabs: Array.isArray(tabs)
      ? tabs.filter((tab): tab is string => typeof tab === "string")
      : [],
    selected: typeof selected === "string" ? selected : null,
  };
}

export function writeTabs(vault: string, open: OpenTabs): void {
  localStorage.setItem(`${PREFIX}${vault}`, JSON.stringify(open));
}
