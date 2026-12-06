import { useState } from "react";
import type { BaseRowView } from "../../shared/bindings/BaseRowView";
import type { CellView } from "../../shared/bindings/CellView";
import type { PropertyValueView } from "../../shared/bindings/PropertyValueView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { Cell } from "./BaseCell";
import styles from "./BaseView.module.css";

const COMPUTED_KEYS = /^(file|formula)\./;

export function isEditable(columnKey: string): boolean {
  return !COMPUTED_KEYS.test(columnKey);
}

export function EditableCell({
  cell,
  row,
  columnKey,
  label,
}: {
  cell: CellView;
  row: BaseRowView;
  columnKey: string;
  label: string;
}) {
  const [editing, setEditing] = useState(false);
  const save = (value: PropertyValueView) =>
    void reportingErrors(() =>
      notesGateway.setNoteProperty(row.path, columnKey, value),
    );

  if (cell.type === "boolean") {
    return (
      <input
        type="checkbox"
        aria-label={label}
        checked={cell.value}
        onChange={(event) =>
          save({ type: "boolean", value: event.currentTarget.checked })
        }
      />
    );
  }
  if (editing) {
    const original = textOf(cell);
    const commit = (text: string) => {
      setEditing(false);
      if (text !== original) {
        save(parse(text, cell));
      }
    };
    return (
      <input
        className={styles.cellInput}
        autoFocus
        aria-label={label}
        defaultValue={original}
        onBlur={(event) => commit(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            commit(event.currentTarget.value);
          } else if (event.key === "Escape") {
            setEditing(false);
          }
        }}
      />
    );
  }
  return (
    <div className={styles.editable} onDoubleClick={() => setEditing(true)}>
      <Cell cell={cell} row={row} opensRow={false} />
    </div>
  );
}

function textOf(cell: CellView): string {
  switch (cell.type) {
    case "null":
      return "";
    case "text":
    case "number":
    case "boolean":
      return String(cell.value);
    case "date":
      return new Date(cell.milliseconds).toISOString().slice(0, 10);
    case "link":
      return cell.label
        ? `[[${cell.target}|${cell.label}]]`
        : `[[${cell.target}]]`;
    case "file":
      return `[[${cell.path}]]`;
    case "list":
      return cell.items.map(textOf).join(", ");
  }
}

function parse(text: string, previous: CellView): PropertyValueView {
  const trimmed = text.trim();
  if (trimmed === "") {
    return { type: "null" };
  }
  if (previous.type === "list") {
    return {
      type: "list",
      items: trimmed
        .split(",")
        .map((item) => item.trim())
        .filter((item) => item !== "")
        .map((item) => ({ type: "text", value: item })),
    };
  }
  const number = Number(trimmed);
  if (previous.type === "number" && !Number.isNaN(number)) {
    return { type: "number", value: number };
  }
  return { type: "text", value: trimmed };
}
