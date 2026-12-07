import { useState, type DragEvent } from "react";
import { ContextMenu } from "../../shared/ui/ContextMenu";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { useTranslation } from "react-i18next";
import { bodyOf, headingsOf, moveSection } from "../editor/outline";
import { useBookmarks } from "../store/bookmarkStore";
import { useEditor } from "../store/editorStore";
import { useReveal } from "../store/revealStore";
import styles from "./SidePanel.module.css";

type Menu = { x: number; y: number; heading: string };
type Drop = { index: number; place: "before" | "after" };

function placeOf(event: DragEvent<HTMLElement>): Drop["place"] {
  const box = event.currentTarget.getBoundingClientRect();
  return event.clientY < box.top + box.height / 2 ? "before" : "after";
}

export function OutlinePanel() {
  const { t } = useTranslation();
  const draft = useEditor((state) => state.draft);
  const path = useEditor((state) => state.path);
  const [menu, setMenu] = useState<Menu | null>(null);
  const [dragged, setDragged] = useState<number | null>(null);
  const [drop, setDrop] = useState<Drop | null>(null);
  const headings = headingsOf(bodyOf(draft));
  if (headings.length === 0) {
    return <p className={styles.empty}>{t("outline.empty")}</p>;
  }
  const top = Math.min(...headings.map((heading) => heading.level));
  return (
    <>
      <ul className={styles.list}>
        {headings.map((heading, index) => (
          <li key={`${heading.line}-${heading.text}`}>
            <button
              type="button"
              draggable
              className={[
                styles.outlineItem,
                drop?.index === index ? styles[drop.place] : "",
              ].join(" ")}
              onDragStart={() => setDragged(index)}
              onDragEnd={() => {
                setDragged(null);
                setDrop(null);
              }}
              onDragOver={(event) => {
                if (dragged === null) {
                  return;
                }
                event.preventDefault();
                setDrop({ index, place: placeOf(event) });
              }}
              onDrop={(event) => {
                event.preventDefault();
                if (dragged !== null) {
                  const { edit } = useEditor.getState();
                  edit(moveSection(draft, dragged, index, placeOf(event)));
                }
                setDragged(null);
                setDrop(null);
              }}
              style={{
                paddingInlineStart: `${(heading.level - top) * 14 + 8}px`,
              }}
              onClick={() => useReveal.getState().reveal(heading.line, index)}
              onContextMenu={(event) => {
                event.preventDefault();
                setMenu({
                  x: event.clientX,
                  y: event.clientY,
                  heading: heading.text,
                });
              }}
            >
              {heading.text}
            </button>
          </li>
        ))}
      </ul>
      {menu && path && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          onClose={() => setMenu(null)}
          items={[
            {
              label: t("bookmarks.addHeading"),
              action: () =>
                void reportingErrors(() =>
                  useBookmarks.getState().add({
                    kind: "file",
                    target: path,
                    subpath: `#${menu.heading}`,
                  }),
                ),
            },
          ]}
        />
      )}
    </>
  );
}
