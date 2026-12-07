import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { GraphView } from "../../shared/bindings/GraphView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useVault } from "../store/vaultStore";
import { GraphCanvas } from "./GraphCanvas";
import { localGraph } from "./graphLayout";
import styles from "./Graph.module.css";

const DEPTHS = [1, 2, 3];

export function LocalGraphPanel({ path }: { path: string }) {
  const { t } = useTranslation();
  const entries = useVault((state) => state.entries);
  const [graph, setGraph] = useState<GraphView | null>(null);
  const [depth, setDepth] = useState(1);

  useEffect(() => {
    let current = true;
    void reportingErrors(async () => {
      const built = await notesGateway.graph();
      if (current) {
        setGraph(built);
      }
    });
    return () => {
      current = false;
    };
  }, [entries]);

  return (
    <div className={styles.local}>
      <label className={styles.depth}>
        {t("graph.depth")}
        <select
          value={depth}
          onChange={(event) => setDepth(Number(event.currentTarget.value))}
        >
          {DEPTHS.map((value) => (
            <option key={value} value={value}>
              {value}
            </option>
          ))}
        </select>
      </label>
      {graph && (
        <GraphCanvas
          graph={localGraph(graph, path, depth)}
          current={path}
          onOpen={(id) => useVault.getState().select(id)}
        />
      )}
    </div>
  );
}
