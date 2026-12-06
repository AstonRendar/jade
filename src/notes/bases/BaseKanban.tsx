import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { BaseRowView } from "../../shared/bindings/BaseRowView";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import type { CellView } from "../../shared/bindings/CellView";
import type { PropertyValueView } from "../../shared/bindings/PropertyValueView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { CardBody } from "./CardBody";
import styles from "./BaseLayouts.module.css";

const COMPUTED_KEYS = /^(file|formula)\./;

type Lane = { key: string; label: CellView; rows: BaseRowView[] };

export function BaseKanban({ table }: { table: BaseTableView }) {
  const { t } = useTranslation();
  const [dragged, setDragged] = useState<string | null>(null);
  const groupBy = table.groupBy;

  if (groupBy === null) {
    return <p className={styles.hint}>{t("bases.kanbanNeedsGroup")}</p>;
  }

  const lanes = lanesOf(table.rows);
  const movable = !COMPUTED_KEYS.test(groupBy);
  const laneName = (lane: Lane) => labelOf(lane.label) ?? t("bases.noValue");
  const move = (path: string, lane: Lane) => {
    const row = table.rows.find((candidate) => candidate.path === path);
    if (!row || JSON.stringify(row.group) === lane.key) {
      return;
    }
    void reportingErrors(() =>
      notesGateway.setNoteProperty(path, groupBy, valueOf(lane.label)),
    );
  };

  return (
    <div className={`${styles.scroller} ${styles.board}`}>
      {lanes.map((lane) => (
        <section
          key={lane.key}
          className={styles.lane}
          aria-label={laneName(lane)}
          onDragOver={(event) => {
            if (dragged !== null) {
              event.preventDefault();
            }
          }}
          onDrop={(event) => {
            event.preventDefault();
            if (dragged !== null) {
              move(dragged, lane);
            }
            setDragged(null);
          }}
        >
          <h2 className={styles.laneTitle}>
            {laneName(lane)}
            <span className={styles.laneCount}>{lane.rows.length}</span>
          </h2>
          {lane.rows.map((row) => {
            const name = row.path.slice(row.path.lastIndexOf("/") + 1);
            return (
              <article
                key={row.path}
                className={styles.card}
                draggable={movable}
                onDragStart={() => setDragged(row.path)}
                onDragEnd={() => setDragged(null)}
              >
                <CardBody table={table} row={row}>
                  {movable && (
                    <select
                      className={styles.moveTo}
                      aria-label={t("bases.moveTo", { name })}
                      value={lane.key}
                      onChange={(event) => {
                        const target = lanes.find(
                          (candidate) =>
                            candidate.key === event.currentTarget.value,
                        );
                        if (target) {
                          move(row.path, target);
                        }
                      }}
                    >
                      {lanes.map((option) => (
                        <option key={option.key} value={option.key}>
                          {laneName(option)}
                        </option>
                      ))}
                    </select>
                  )}
                </CardBody>
              </article>
            );
          })}
        </section>
      ))}
    </div>
  );
}

function lanesOf(rows: BaseRowView[]): Lane[] {
  const lanes: Lane[] = [];
  for (const row of rows) {
    const key = JSON.stringify(row.group);
    const lane = lanes.find((candidate) => candidate.key === key);
    if (lane) {
      lane.rows.push(row);
    } else {
      lanes.push({ key, label: row.group, rows: [row] });
    }
  }
  return lanes;
}

function labelOf(cell: CellView): string | null {
  switch (cell.type) {
    case "null":
      return null;
    case "text":
      return cell.value;
    case "number":
    case "boolean":
      return String(cell.value);
    case "date":
      return new Date(cell.milliseconds).toISOString().slice(0, 10);
    case "link":
      return cell.label ?? cell.target;
    case "file":
      return cell.path;
    case "list":
      return cell.items.map((item) => labelOf(item) ?? "").join(", ");
  }
}

function valueOf(cell: CellView): PropertyValueView {
  switch (cell.type) {
    case "null":
      return { type: "null" };
    case "text":
    case "number":
    case "boolean":
      return cell;
    case "date":
      return {
        type: "text",
        value: new Date(cell.milliseconds).toISOString().slice(0, 10),
      };
    case "link":
      return { type: "text", value: `[[${cell.target}]]` };
    case "file":
      return { type: "text", value: `[[${cell.path}]]` };
    case "list":
      return { type: "list", items: cell.items.map(valueOf) };
  }
}
