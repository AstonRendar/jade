import { useState, type DragEvent } from "react";
import { useTranslation } from "react-i18next";
import type { BookmarkView } from "../../shared/bindings/BookmarkView";
import { PromptDialog } from "../../shared/ui/Dialog";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { useBookmarks } from "../store/bookmarkStore";
import { bookmarkLabel, openBookmark } from "./openBookmark";
import styles from "./SidePanel.module.css";

const ICONS: Record<string, string> = {
  file: "📄",
  folder: "📁",
  search: "⌕",
  group: "▾",
};

export function BookmarksPanel() {
  const { t } = useTranslation();
  const items = useBookmarks((state) => state.items);
  const [naming, setNaming] = useState(false);

  return (
    <>
      <div className={styles.toolbar}>
        <button type="button" onClick={() => setNaming(true)}>
          {t("bookmarks.newGroup")}
        </button>
      </div>
      {items.length === 0 ? (
        <p className={styles.empty}>{t("bookmarks.empty")}</p>
      ) : (
        <BookmarkList items={items} parent={[]} />
      )}
      {naming && (
        <PromptDialog
          title={t("bookmarks.newGroup")}
          submitLabel={t("bookmarks.create")}
          onCancel={() => setNaming(false)}
          onSubmit={(title) => {
            setNaming(false);
            void reportingErrors(() =>
              useBookmarks
                .getState()
                .add({ kind: "group", target: title, subpath: null }),
            );
          }}
        />
      )}
    </>
  );
}

function BookmarkList({
  items,
  parent,
}: {
  items: BookmarkView[];
  parent: number[];
}) {
  return (
    <ul className={styles.list} role={parent.length === 0 ? "tree" : "group"}>
      {items.map((item, index) => (
        <BookmarkItem
          key={`${index}-${item.kind}-${bookmarkLabel(item)}`}
          item={item}
          position={[...parent, index]}
        />
      ))}
    </ul>
  );
}

const DRAG_TYPE = "application/x-jade-bookmark";

function BookmarkItem({
  item,
  position,
}: {
  item: BookmarkView;
  position: number[];
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(true);
  const group = item.kind === "group";
  const label = bookmarkLabel(item);

  const drop = (event: DragEvent) => {
    const from = event.dataTransfer.getData(DRAG_TYPE);
    if (!from) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    const to = group ? [...position, item.items.length] : position;
    void reportingErrors(() =>
      useBookmarks.getState().move(JSON.parse(from) as number[], to),
    );
  };

  return (
    <li
      role="treeitem"
      aria-expanded={group ? open : undefined}
      aria-label={label}
    >
      <div
        className={styles.bookmarkRow}
        style={{ paddingInlineStart: (position.length - 1) * 14 }}
        draggable
        onDragStart={(event) => {
          event.stopPropagation();
          event.dataTransfer.setData(DRAG_TYPE, JSON.stringify(position));
        }}
        onDragOver={(event) => event.preventDefault()}
        onDrop={drop}
      >
        <button
          type="button"
          className={styles.bookmark}
          onClick={() => (group ? setOpen(!open) : openBookmark(item))}
        >
          <span aria-hidden>
            {group && !open ? "▸" : (ICONS[item.kind] ?? "☆")}
          </span>
          {label}
        </button>
        <button
          type="button"
          className={styles.remove}
          aria-label={t("bookmarks.remove", { name: label })}
          title={t("bookmarks.remove", { name: label })}
          onClick={() =>
            void reportingErrors(() => useBookmarks.getState().remove(position))
          }
        >
          ✕
        </button>
      </div>
      {group && open && item.items.length > 0 && (
        <BookmarkList items={item.items} parent={position} />
      )}
    </li>
  );
}
