import { useRef, useState, type MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { useVault, type Pane } from "../notes/store/vaultStore";
import { ContextMenu } from "../shared/ui/ContextMenu";
import styles from "./TabBar.module.css";

const MIDDLE_BUTTON = 1;

type Menu = { path: string; x: number; y: number };

export function TabBar({ pane }: { pane: Pane }) {
  const { t } = useTranslation();
  const { tabs, selected } = pane;
  const { select, closeTab, closeOtherTabs, closeAllTabs, moveTab, split } =
    useVault.getState();
  const dragged = useRef<string | null>(null);
  const [menu, setMenu] = useState<Menu | null>(null);

  if (tabs.length === 0) {
    return null;
  }

  const dropOn = (before: string | null) => {
    if (dragged.current !== null && dragged.current !== before) {
      moveTab(dragged.current, before);
    }
    dragged.current = null;
  };

  return (
    <div
      role="tablist"
      aria-label={t("tabs.label")}
      className={styles.bar}
      onDragOver={(event) => event.preventDefault()}
      onDrop={() => dropOn(null)}
    >
      {tabs.map((path) => {
        const name = titleOf(path);
        const closeOnMiddleClick = (event: MouseEvent) => {
          if (event.button === MIDDLE_BUTTON) {
            event.preventDefault();
            closeTab(path);
          }
        };
        return (
          <div
            key={path}
            className={styles.tab}
            data-active={path === selected}
            title={path}
            draggable
            onDragStart={() => {
              dragged.current = path;
            }}
            onDragOver={(event) => event.preventDefault()}
            onDrop={(event) => {
              event.stopPropagation();
              dropOn(path);
            }}
            onAuxClick={closeOnMiddleClick}
            onContextMenu={(event) => {
              event.preventDefault();
              setMenu({ path, x: event.clientX, y: event.clientY });
            }}
          >
            <button
              type="button"
              role="tab"
              aria-selected={path === selected}
              className={styles.title}
              onClick={() => select(path)}
            >
              {name}
            </button>
            <button
              type="button"
              className={styles.close}
              aria-label={t("tabs.close", { name })}
              onClick={() => closeTab(path)}
            >
              ×
            </button>
          </div>
        );
      })}
      {menu && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          items={[
            { label: t("tabs.closeTab"), action: () => closeTab(menu.path) },
            {
              label: t("tabs.closeOthers"),
              action: () => closeOtherTabs(menu.path),
            },
            { label: t("tabs.closeAll"), action: closeAllTabs },
            {
              label: t("tabs.splitRight"),
              action: () => split("row", menu.path),
            },
            {
              label: t("tabs.splitDown"),
              action: () => split("column", menu.path),
            },
          ]}
          onClose={() => setMenu(null)}
        />
      )}
    </div>
  );
}

function titleOf(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1).replace(/\.md$/i, "");
}
