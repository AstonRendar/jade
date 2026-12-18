import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { BaseView } from "../notes/bases/BaseView";
import { isBase } from "../notes/bases/isBase";
import { CanvasBoard } from "../notes/canvas/CanvasBoard";
import { isCanvas } from "../notes/canvas/isCanvas";
import { NoteView } from "../notes/editor/NoteView";
import { isImage } from "../notes/images/imageFiles";
import { ImageView } from "../notes/images/ImageView";
import { EditorContext, editorFor } from "../notes/store/editorStore";
import { editorKey } from "../notes/store/panes";
import { useVault, type Pane } from "../notes/store/vaultStore";
import { reportingErrors } from "../shared/ui/notificationStore";
import styles from "./Panes.module.css";
import { TabBar } from "./TabBar";

export function Panes() {
  const panes = useVault((state) => state.panes);
  const direction = useVault((state) => state.direction);
  const activePane = useVault((state) => state.activePane);
  return (
    <div className={styles.panes} data-direction={direction}>
      {panes.map((pane) => (
        <PaneView
          key={pane.id}
          pane={pane}
          active={pane.id === activePane}
          split={panes.length > 1}
        />
      ))}
    </div>
  );
}

function PaneView({
  pane,
  active,
  split,
}: {
  pane: Pane;
  active: boolean;
  split: boolean;
}) {
  const { t } = useTranslation();

  const focus = () => {
    if (!active) {
      useVault.getState().focusPane(pane.id);
    }
  };

  return (
    <section
      className={styles.pane}
      data-active={active}
      data-split={split}
      aria-label={t("panes.pane")}
      onPointerDownCapture={focus}
      onFocusCapture={focus}
    >
      <TabBar pane={pane} />
      {pane.stacked ? (
        <div className={styles.stack}>
          {pane.tabs.map((tab) => (
            <div
              key={tab}
              className={styles.column}
              data-active={tab === pane.selected}
              onPointerDownCapture={() => useVault.getState().select(tab)}
              onFocusCapture={() => useVault.getState().select(tab)}
            >
              <h2 className={styles.spine}>{titleOf(tab)}</h2>
              <FileView path={tab} editor={editorKey(pane, tab)} />
            </div>
          ))}
        </div>
      ) : pane.selected !== null ? (
        <FileView path={pane.selected} editor={editorKey(pane)} />
      ) : (
        <p className={styles.placeholder}>{t("layout.selectNote")}</p>
      )}
    </section>
  );
}

function FileView({ path, editor }: { path: string; editor: string }) {
  const note = !isBase(path) && !isImage(path) && !isCanvas(path);

  useEffect(() => {
    if (note) {
      void reportingErrors(() => editorFor(editor).getState().load(path));
    }
  }, [editor, path, note]);

  if (isBase(path)) {
    return <BaseView key={path} path={path} />;
  }
  if (isCanvas(path)) {
    return <CanvasBoard key={path} path={path} />;
  }
  if (isImage(path)) {
    return <ImageView key={path} path={path} />;
  }
  return (
    <EditorContext.Provider value={editor}>
      <NoteView />
    </EditorContext.Provider>
  );
}

function titleOf(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1).replace(/\.md$/i, "");
}
