import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { BaseView } from "../notes/bases/BaseView";
import { isBase } from "../notes/bases/isBase";
import { NoteView } from "../notes/editor/NoteView";
import { isImage } from "../notes/images/imageFiles";
import { ImageView } from "../notes/images/ImageView";
import { editorFor, PaneContext } from "../notes/store/editorStore";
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
  const { selected } = pane;
  const note =
    selected !== null && !isBase(selected) && !isImage(selected)
      ? selected
      : null;

  useEffect(() => {
    if (note !== null) {
      void reportingErrors(() => editorFor(pane.id).getState().load(note));
    }
  }, [pane.id, note]);

  const focus = () => {
    if (!active) {
      useVault.getState().focusPane(pane.id);
    }
  };

  return (
    <PaneContext.Provider value={pane.id}>
      <section
        className={styles.pane}
        data-active={active}
        data-split={split}
        aria-label={t("panes.pane")}
        onPointerDownCapture={focus}
        onFocusCapture={focus}
      >
        <TabBar pane={pane} />
        {selected !== null && isBase(selected) ? (
          <BaseView key={selected} path={selected} />
        ) : selected !== null && isImage(selected) ? (
          <ImageView key={selected} path={selected} />
        ) : note !== null ? (
          <NoteView />
        ) : (
          <p className={styles.placeholder}>{t("layout.selectNote")}</p>
        )}
      </section>
    </PaneContext.Provider>
  );
}
