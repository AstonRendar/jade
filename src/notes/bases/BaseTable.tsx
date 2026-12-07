import {
  type ClipboardEvent,
  type KeyboardEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { BaseColumnView } from "../../shared/bindings/BaseColumnView";
import type { BaseRowView } from "../../shared/bindings/BaseRowView";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import type { CellView } from "../../shared/bindings/CellView";
import type { PropertyValueView } from "../../shared/bindings/PropertyValueView";
import { Cell, columnLabel, FILE_LINK_COLUMNS } from "./BaseCell";
import { parse, textOf, valueOf } from "./cellValues";
import { compareCells } from "./compareCells";
import { EditableCell, isEditable } from "./EditableCell";
import { useEditHistory } from "./useEditHistory";
import styles from "./BaseView.module.css";

const DEFAULT_COLUMN_WIDTH = 160;

const MOVES: Record<string, [number, number]> = {
  ArrowUp: [-1, 0],
  ArrowDown: [1, 0],
  ArrowLeft: [0, -1],
  ArrowRight: [0, 1],
};

export type Sorting = { column: number; descending: boolean } | null;

type Position = { path: string; column: number };

type BaseTableProps = {
  table: BaseTableView;
  sorting: Sorting;
  onSort: (sorting: Sorting) => void;
  collapsed: ReadonlySet<string>;
  onToggle: (group: string) => void;
};

export function BaseTable({
  table,
  sorting,
  onSort,
  collapsed,
  onToggle,
}: BaseTableProps) {
  const { t } = useTranslation();
  const history = useEditHistory();
  const grid = useRef<HTMLTableElement>(null);
  const refocus = useRef(false);
  const [selected, setSelected] = useState<Position | null>(null);
  const [draft, setDraft] = useState<string | null>(null);

  const groups = grouped(table.rows, sorting);
  const visible = groups.flatMap((group) =>
    collapsed.has(group.key) ? [] : group.rows,
  );
  const rowIndex = visible.findIndex((row) => row.path === selected?.path);
  const row = visible[rowIndex];
  const column = selected ? table.columns[selected.column] : undefined;
  const cell = selected ? row?.cells[selected.column] : undefined;
  const editable = column !== undefined && isEditable(column.key);

  useEffect(() => {
    grid.current
      ?.querySelector('[aria-selected="true"]')
      ?.scrollIntoView?.({ block: "nearest", inline: "nearest" });
  }, [selected]);

  useEffect(() => {
    if (draft === null && refocus.current) {
      refocus.current = false;
      grid.current?.focus();
    }
  }, [draft]);

  useEffect(() => {
    const element = grid.current;
    const enable = (event: Event) => {
      if (!isTyping(event.target) && cell) {
        event.preventDefault();
      }
    };
    const events = ["beforecopy", "beforecut", "beforepaste"];
    events.forEach((name) => element?.addEventListener(name, enable));
    return () =>
      events.forEach((name) => element?.removeEventListener(name, enable));
  }, [cell]);

  const save = (
    target: BaseRowView,
    index: number,
    value: PropertyValueView,
  ) => {
    const key = table.columns[index]?.key;
    const before = target.cells[index];
    if (key === undefined || before === undefined) {
      return;
    }
    const previous = valueOf(before);
    if (JSON.stringify(previous) !== JSON.stringify(value)) {
      history.apply({ path: target.path, key, before: previous, after: value });
    }
  };
  const saveSelected = (value: PropertyValueView) => {
    if (row && selected && editable) {
      save(row, selected.column, value);
    }
  };
  const select = (next: number, nextColumn: number) => {
    const target = visible[Math.min(Math.max(next, 0), visible.length - 1)];
    if (target) {
      setSelected({
        path: target.path,
        column: Math.min(Math.max(nextColumn, 0), table.columns.length - 1),
      });
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLTableElement>) => {
    if (isTyping(event.target)) {
      return;
    }
    const command = event.metaKey || event.ctrlKey;
    const key = event.key.toLowerCase();
    const handled = () => event.preventDefault();
    if (command && key === "z") {
      handled();
      if (event.shiftKey) {
        history.redo();
      } else {
        history.undo();
      }
      return;
    }
    if (command && key === "y") {
      handled();
      history.redo();
      return;
    }
    const move = MOVES[event.key];
    if (move) {
      handled();
      if (selected && row) {
        select(rowIndex + move[0], selected.column + move[1]);
      } else {
        select(0, 0);
      }
      return;
    }
    if (!selected || !cell) {
      return;
    }
    if (event.key === "Home" || event.key === "End") {
      handled();
      select(rowIndex, event.key === "Home" ? 0 : table.columns.length - 1);
    } else if (event.key === "Escape") {
      setSelected(null);
    } else if (!editable) {
      return;
    } else if (cell.type === "boolean") {
      if (event.key === "Enter" || event.key === " ") {
        handled();
        saveSelected({ type: "boolean", value: !cell.value });
      }
    } else if (event.key === "Enter" || event.key === "F2") {
      handled();
      setDraft(textOf(cell));
    } else if (event.key === "Delete" || event.key === "Backspace") {
      handled();
      saveSelected({ type: "null" });
    } else if (event.key.length === 1 && !command && !event.altKey) {
      handled();
      setDraft(event.key);
    }
  };
  const onCopy = (event: ClipboardEvent<HTMLTableElement>) => {
    if (!isTyping(event.target) && cell) {
      event.preventDefault();
      event.clipboardData.setData("text/plain", textOf(cell));
    }
  };
  const onCut = (event: ClipboardEvent<HTMLTableElement>) => {
    onCopy(event);
    if (!isTyping(event.target)) {
      saveSelected({ type: "null" });
    }
  };
  const onPaste = (event: ClipboardEvent<HTMLTableElement>) => {
    if (!isTyping(event.target) && cell && editable) {
      event.preventDefault();
      saveSelected(parse(event.clipboardData.getData("text/plain"), cell));
    }
  };

  return (
    <div className={styles.scroller}>
      <table
        ref={grid}
        role="grid"
        tabIndex={0}
        className={styles.table}
        style={{ width: `${tableWidth(table.columns)}px` }}
        onKeyDown={onKeyDown}
        onCopy={onCopy}
        onCut={onCut}
        onPaste={onPaste}
      >
        <colgroup>
          {table.columns.map((item) => (
            <col
              key={item.key}
              style={{ width: `${item.width ?? DEFAULT_COLUMN_WIDTH}px` }}
            />
          ))}
        </colgroup>
        <thead>
          <tr>
            {table.columns.map((item, index) => (
              <th
                key={item.key}
                scope="col"
                aria-sort={ariaSort(sorting, index)}
              >
                <button
                  type="button"
                  onClick={() => onSort(nextSorting(sorting, index))}
                >
                  {columnLabel(item, t)}
                </button>
              </th>
            ))}
          </tr>
        </thead>
        {groups.map((group) => (
          <tbody key={group.key}>
            {table.groupBy !== null && (
              <tr className={styles.groupRow}>
                <th scope="rowgroup" colSpan={table.columns.length}>
                  <button
                    type="button"
                    className={styles.groupTitle}
                    aria-expanded={!collapsed.has(group.key)}
                    onClick={() => onToggle(group.key)}
                  >
                    {group.label.type === "null" ? (
                      t("bases.noValue")
                    ) : (
                      <Cell cell={group.label} opensRow={false} />
                    )}
                    <span className={styles.groupCount}>
                      {group.rows.length}
                    </span>
                  </button>
                </th>
              </tr>
            )}
            {!collapsed.has(group.key) &&
              group.rows.map((item) => (
                <tr key={item.path}>
                  {item.cells.map((value, index) => {
                    const isSelected =
                      selected?.path === item.path && selected.column === index;
                    return (
                      <td
                        key={table.columns[index]?.key ?? index}
                        role="gridcell"
                        aria-selected={isSelected}
                        className={isSelected ? styles.selected : undefined}
                        onClick={() =>
                          setSelected({ path: item.path, column: index })
                        }
                      >
                        <TableCell
                          table={table}
                          cell={value}
                          row={item}
                          index={index}
                          draft={isSelected ? draft : null}
                          onEdit={() => {
                            setSelected({ path: item.path, column: index });
                            setDraft(textOf(value));
                          }}
                          onSave={(next) => save(item, index, next)}
                          onDone={(byKeyboard) => {
                            refocus.current = byKeyboard;
                            setDraft(null);
                          }}
                        />
                      </td>
                    );
                  })}
                </tr>
              ))}
          </tbody>
        ))}
        {table.summaries.some(Boolean) && (
          <tfoot>
            <tr>
              {table.summaries.map((summary, index) => (
                <td key={table.columns[index]?.key ?? index}>
                  {summary && (
                    <span className={styles.summary}>
                      <span className={styles.summaryName}>
                        {t(`bases.summaries.${summary.name}`, {
                          defaultValue: summary.name,
                        })}
                      </span>
                      <Cell cell={summary.value} opensRow={false} />
                    </span>
                  )}
                </td>
              ))}
            </tr>
          </tfoot>
        )}
      </table>
    </div>
  );
}

function TableCell({
  table,
  cell,
  row,
  index,
  draft,
  onEdit,
  onSave,
  onDone,
}: {
  table: BaseTableView;
  cell: CellView;
  row: BaseRowView;
  index: number;
  draft: string | null;
  onEdit: () => void;
  onSave: (value: PropertyValueView) => void;
  onDone: (byKeyboard: boolean) => void;
}) {
  const { t } = useTranslation();
  const column = table.columns[index];
  if (column && isEditable(column.key)) {
    return (
      <EditableCell
        cell={cell}
        row={row}
        label={columnLabel(column, t)}
        draft={draft}
        onEdit={onEdit}
        onSave={onSave}
        onDone={onDone}
      />
    );
  }
  return (
    <Cell
      cell={cell}
      row={row}
      opensRow={FILE_LINK_COLUMNS.has(column?.key ?? "")}
    />
  );
}

function isTyping(target: EventTarget | null): boolean {
  return target instanceof HTMLInputElement && target.type !== "checkbox";
}

function tableWidth(columns: BaseColumnView[]): number {
  return columns.reduce(
    (total, column) => total + (column.width ?? DEFAULT_COLUMN_WIDTH),
    0,
  );
}

function nextSorting(current: Sorting, column: number): Sorting {
  if (current?.column !== column) {
    return { column, descending: false };
  }
  return current.descending ? null : { column, descending: true };
}

function ariaSort(sorting: Sorting, column: number) {
  if (sorting?.column !== column) {
    return undefined;
  }
  return sorting.descending ? "descending" : "ascending";
}

type RowGroup = { key: string; label: CellView; rows: BaseRowView[] };

function grouped(rows: BaseRowView[], sorting: Sorting): RowGroup[] {
  const groups: RowGroup[] = [];
  for (const row of rows) {
    const key = JSON.stringify(row.group);
    const last = groups[groups.length - 1];
    if (last?.key === key) {
      last.rows.push(row);
    } else {
      groups.push({ key, label: row.group, rows: [row] });
    }
  }
  return groups.map((group) => ({
    ...group,
    rows: sorted(group.rows, sorting),
  }));
}

function sorted(rows: BaseRowView[], sorting: Sorting): BaseRowView[] {
  if (sorting === null) {
    return rows;
  }
  const { column, descending } = sorting;
  return [...rows].sort((a, b) => {
    const order = compareCells(a.cells[column], b.cells[column]);
    return descending ? -order : order;
  });
}
