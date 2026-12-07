import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { GraphView } from "../../shared/bindings/GraphView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useVault } from "../store/vaultStore";
import { GraphCanvas } from "./GraphCanvas";
import styles from "./Graph.module.css";

export function GraphDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const selected = useVault((state) => state.selected);
  const [graph, setGraph] = useState<GraphView | null>(null);
  const dialog = useRef<HTMLDivElement>(null);

  useEffect(() => dialog.current?.focus(), []);

  useEffect(() => {
    void reportingErrors(async () => setGraph(await notesGateway.graph()));
  }, []);

  return (
    <div
      ref={dialog}
      tabIndex={-1}
      className={styles.dialog}
      role="dialog"
      aria-modal="true"
      aria-label={t("graph.title")}
      onKeyDown={(event) => event.key === "Escape" && onClose()}
    >
      <header className={styles.dialogHeader}>
        <h2>{t("graph.title")}</h2>
        <button type="button" onClick={onClose}>
          {t("common.close")}
        </button>
      </header>
      {graph && (
        <GraphCanvas
          graph={graph}
          current={selected}
          onOpen={(id) => {
            useVault.getState().select(id);
            onClose();
          }}
        />
      )}
    </div>
  );
}
