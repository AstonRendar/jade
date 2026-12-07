import type { BaseRowView } from "../../shared/bindings/BaseRowView";
import type { CellView } from "../../shared/bindings/CellView";
import type { PropertyValueView } from "../../shared/bindings/PropertyValueView";
import { Cell } from "./BaseCell";
import { parse, textOf } from "./cellValues";
import styles from "./BaseView.module.css";

const COMPUTED_KEYS = /^(file|formula)\./;

export function isEditable(columnKey: string): boolean {
  return !COMPUTED_KEYS.test(columnKey);
}

export function EditableCell({
  cell,
  row,
  label,
  draft,
  onEdit,
  onSave,
  onDone,
}: {
  cell: CellView;
  row: BaseRowView;
  label: string;
  draft: string | null;
  onEdit: () => void;
  onSave: (value: PropertyValueView) => void;
  onDone: (byKeyboard: boolean) => void;
}) {
  if (cell.type === "boolean") {
    return (
      <input
        type="checkbox"
        aria-label={label}
        checked={cell.value}
        onChange={(event) =>
          onSave({ type: "boolean", value: event.currentTarget.checked })
        }
      />
    );
  }
  if (draft !== null) {
    const commit = (text: string, byKeyboard: boolean) => {
      onDone(byKeyboard);
      if (text !== textOf(cell)) {
        onSave(parse(text, cell));
      }
    };
    return (
      <input
        className={styles.cellInput}
        autoFocus
        aria-label={label}
        defaultValue={draft}
        onBlur={(event) => commit(event.currentTarget.value, false)}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            commit(event.currentTarget.value, true);
          } else if (event.key === "Escape") {
            onDone(true);
          }
        }}
      />
    );
  }
  return (
    <div className={styles.editable} onDoubleClick={onEdit}>
      <Cell cell={cell} row={row} opensRow={false} />
    </div>
  );
}
