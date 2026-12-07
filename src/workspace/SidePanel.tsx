import { useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { LocalGraphPanel } from "../notes/graph/LocalGraphPanel";
import { PropertiesView } from "../notes/properties/PropertiesView";
import { BookmarksPanel } from "../notes/ui/BookmarksPanel";
import { BacklinksPanel } from "../notes/ui/BacklinksPanel";
import { FootnotesPanel } from "../notes/ui/FootnotesPanel";
import { OutgoingLinksPanel } from "../notes/ui/OutgoingLinksPanel";
import { OutlinePanel } from "../notes/ui/OutlinePanel";
import { TagsPanel } from "../notes/ui/TagsPanel";
import { HistoryPanel } from "../sync/ui/HistoryPanel";
import styles from "./SidePanel.module.css";

type Tab =
  | "backlinks"
  | "outgoing"
  | "graph"
  | "outline"
  | "footnotes"
  | "tags"
  | "bookmarks"
  | "properties"
  | "history";

const TABS: Array<{ tab: Tab; icon: string }> = [
  { tab: "backlinks", icon: "↩" },
  { tab: "outgoing", icon: "↪" },
  { tab: "graph", icon: "⋰" },
  { tab: "outline", icon: "☰" },
  { tab: "footnotes", icon: "¹" },
  { tab: "tags", icon: "#" },
  { tab: "bookmarks", icon: "🔖" },
  { tab: "properties", icon: "≡" },
  { tab: "history", icon: "◷" },
];

export function SidePanel({ path }: { path: string }) {
  const { t } = useTranslation();
  const [tab, setTab] = useState<Tab>("backlinks");
  const labels: Record<Tab, string> = {
    backlinks: t("navigation.backlinks"),
    outgoing: t("outgoing.title"),
    graph: t("graph.local"),
    outline: t("outline.title"),
    footnotes: t("footnotes.title"),
    tags: t("tags.title"),
    bookmarks: t("bookmarks.title"),
    properties: t("properties.title"),
    history: t("history.title"),
  };
  const panels: Record<Tab, ReactNode> = {
    backlinks: <BacklinksPanel path={path} />,
    outgoing: <OutgoingLinksPanel />,
    graph: <LocalGraphPanel path={path} />,
    outline: <OutlinePanel />,
    footnotes: <FootnotesPanel />,
    tags: <TagsPanel />,
    bookmarks: <BookmarksPanel />,
    properties: <PropertiesView />,
    history: <HistoryPanel path={path} />,
  };
  return (
    <aside className={styles.panel}>
      <div role="tablist" className={styles.tabs}>
        {TABS.map(({ tab: option, icon }) => (
          <button
            key={option}
            type="button"
            role="tab"
            aria-label={labels[option]}
            title={labels[option]}
            aria-selected={tab === option}
            onClick={() => setTab(option)}
          >
            {icon}
          </button>
        ))}
      </div>
      <h2 className={styles.title}>{labels[tab]}</h2>
      <div role="tabpanel" aria-label={labels[tab]} className={styles.content}>
        {panels[tab]}
      </div>
    </aside>
  );
}
