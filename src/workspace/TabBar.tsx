import { useState, type MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { create } from "zustand";
import { useVault, type Pane } from "../notes/store/vaultStore";
import { ContextMenu } from "../shared/ui/ContextMenu";
import { reportingErrors } from "../shared/ui/notificationStore";
import { usePlatform } from "./platformStore";
import { moveToNewWindow } from "./popout";
import styles from "./TabBar.module.css";

const MIDDLE_BUTTON = 1;

type Menu = { path: string; x: number; y: number };

type DraggedTab = { pane: number; path: string };

const useDraggedTab = create<{ tab: DraggedTab | null }>(() => ({
  tab: null,
}));

export function TabBar({ pane }: { pane: Pane }) {
  const { t } = useTranslation();
  const { tabs, selected } = pane;
  const canOpenWindows = usePlatform(
    (state) => state.capabilities?.canOpenWindows ?? false,
  );
  const {
    select,
    closeTab,
    closeOtherTabs,
    closeAllTabs,
    moveTabToPane,
    split,
    toggleStacked,
  } = useVault.getState();
  const [menu, setMenu] = useState<Menu | null>(null);

  if (tabs.length === 0) {
    return null;
  }

  const dropOn = (before: string | null) => {
    const dragged = useDraggedTab.getState().tab;
    if (dragged !== null && dragged.path !== before) {
      moveTabToPane(dragged.path, dragged.pane, pane.id, before);
    }
    useDraggedTab.setState({ tab: null });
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
            onDragStart={() =>
              useDraggedTab.setState({ tab: { pane: pane.id, path } })
            }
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
            {
              label: t(pane.stacked ? "tabs.unstack" : "tabs.stack"),
              action: () => toggleStacked(pane.id),
            },
            ...(canOpenWindows
              ? [
                  {
                    label: t("tabs.moveToNewWindow"),
                    action: () =>
                      void reportingErrors(() => moveToNewWindow(menu.path)),
                  },
                ]
              : []),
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
