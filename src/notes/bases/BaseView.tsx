import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { BaseColumnView } from "../../shared/bindings/BaseColumnView";
import type { BaseRowView } from "../../shared/bindings/BaseRowView";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import type { CellView } from "../../shared/bindings/CellView";
import type { EmbeddedBaseView } from "../../shared/bindings/EmbeddedBaseView";
import type { ErrorView } from "../../shared/bindings/ErrorView";
import type { ViewEditView } from "../../shared/bindings/ViewEditView";
import type { ViewSettingsView } from "../../shared/bindings/ViewSettingsView";
import { PromptDialog } from "../../shared/ui/Dialog";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { usePropertyCatalog } from "../store/propertyStore";
import { useVault } from "../store/vaultStore";
import { notesGateway } from "../gateway/notesGateway";
import styles from "./BaseView.module.css";
import { BaseCards } from "./BaseCards";
import { BaseKanban } from "./BaseKanban";
import { BaseList } from "./BaseList";
import { Cell, columnLabel, FILE_LINK_COLUMNS } from "./BaseCell";
import { compareCells } from "./compareCells";
import { EditableCell, isEditable } from "./EditableCell";
import { BASE_EXTENSION } from "./isBase";
import { ViewSettingsDialog } from "./ViewSettingsDialog";

const DEFAULT_COLUMN_WIDTH = 160;

const FILE_PROPERTIES = [
  "file.name",
  "file.basename",
  "file.path",
  "file.folder",
  "file.ext",
  "file.size",
  "file.ctime",
  "file.mtime",
  "file.tags",
];

type Editing = "configure" | "add" | "note" | null;

type Sorting = { column: number; descending: boolean } | null;

type BaseViewProps = {
  path: string;
  embed?: EmbeddedBaseView;
  initialView?: string;
};

export function BaseView({ path, embed, initialView }: BaseViewProps) {
  const { t } = useTranslation();
  const [view, setView] = useState<string | null>(initialView ?? null);
  const [table, setTable] = useState<BaseTableView | null>(null);
  const [error, setError] = useState<ErrorView | null>(null);
  const [sorting, setSorting] = useState<Sorting>(null);
  const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(new Set());
  const [revision, setRevision] = useState(0);
  const [editing, setEditing] = useState<Editing>(null);
  const catalog = usePropertyCatalog((state) => state.catalog);

  useEffect(() => {
    const stop = notesGateway.onChanged(() =>
      setRevision((value) => value + 1),
    );
    return () => void stop.then((unlisten) => unlisten());
  }, []);

  useEffect(() => {
    let current = true;
    const query = embed
      ? notesGateway.queryEmbeddedBase(path, embed, view)
      : notesGateway.queryBase(path, view);
    query.then(
      (result) => {
        if (current) {
          setTable(result);
          setError(null);
        }
      },
      (failure: ErrorView) => {
        if (current) {
          setError(failure);
        }
      },
    );
    return () => {
      current = false;
    };
  }, [path, embed, view, revision]);

  const title = path
    .slice(path.lastIndexOf("/") + 1)
    .replace(BASE_EXTENSION, "");
  const groups = table ? grouped(table.rows, sorting) : [];
  const toggle = (key: string) => {
    const next = new Set(collapsed);
    if (!next.delete(key)) {
      next.add(key);
    }
    setCollapsed(next);
  };

  const openEditor = (mode: Editing) => {
    void usePropertyCatalog.getState().load();
    setEditing(mode);
  };
  const edit = (
    change: ViewEditView,
    show: (index: number) => string | null,
  ) => {
    if (!table) {
      return;
    }
    setEditing(null);
    notesGateway.editBaseView(path, table.view, change).then(
      (index) => {
        setSorting(null);
        setCollapsed(new Set());
        setView(show(index));
        setRevision((value) => value + 1);
      },
      (failure: ErrorView) => setError(failure),
    );
  };
  const remaining = (table?.views ?? []).filter(
    (_, index) => index !== table?.view,
  );

  return (
    <section className={embed ? styles.embedded : styles.base}>
      <header className={styles.header}>
        {!embed && <h1>{title}</h1>}
        {table && table.views.length > 1 && (
          <div role="tablist" className={styles.views}>
            {table.views.map((summary, index) => (
              <button
                key={`${summary.name}-${index}`}
                type="button"
                role="tab"
                aria-selected={table.view === index}
                onClick={() => {
                  setSorting(null);
                  setCollapsed(new Set());
                  setView(summary.name);
                }}
              >
                {summary.name || t("bases.untitledView")}
              </button>
            ))}
          </div>
        )}
        {table && (
          <span className={styles.count}>
            {t("bases.results", { count: table.total })}
          </span>
        )}
        {table && !embed && (
          <div className={styles.viewActions}>
            <button type="button" onClick={() => setEditing("note")}>
              {t("bases.newNote")}
            </button>
            <button type="button" onClick={() => openEditor("configure")}>
              {t("bases.settings.configure")}
            </button>
            <button type="button" onClick={() => openEditor("add")}>
              {t("bases.settings.addView")}
            </button>
          </div>
        )}
      </header>
      {table && editing === "note" && (
        <PromptDialog
          title={t("bases.newNote")}
          submitLabel={t("common.create")}
          onSubmit={(title) => {
            setEditing(null);
            void reportingErrors(() =>
              useVault
                .getState()
                .addNoteToBase(
                  path,
                  table.views[table.view]?.name ?? null,
                  title,
                ),
            );
          }}
          onCancel={() => setEditing(null)}
        />
      )}
      {table && (editing === "configure" || editing === "add") && (
        <ViewSettingsDialog
          title={t(
            editing === "add"
              ? "bases.settings.addView"
              : "bases.settings.configure",
          )}
          initial={
            editing === "add"
              ? newView(table.settings, t("bases.settings.newView"))
              : table.settings
          }
          properties={[...FILE_PROPERTIES, ...catalog.map((item) => item.name)]}
          displayNames={Object.fromEntries(
            table.columns.flatMap((column) =>
              column.displayName ? [[column.key, column.displayName]] : [],
            ),
          )}
          canDelete={table.views.length > 1}
          onCancel={() => setEditing(null)}
          onSave={(settings) =>
            edit(
              editing === "add"
                ? { type: "add", settings }
                : { type: "configure", settings },
              () => settings.name,
            )
          }
          onDuplicate={
            editing === "configure"
              ? () => {
                  const name = t("bases.settings.copyName", {
                    name: table.settings.name || t("bases.untitledView"),
                  });
                  edit({ type: "duplicate", name }, () => name);
                }
              : undefined
          }
          onDelete={
            editing === "configure"
              ? () =>
                  edit(
                    { type: "delete" },
                    (index) => remaining[index]?.name ?? null,
                  )
              : undefined
          }
        />
      )}
      {error ? (
        <p role="alert" className={styles.error}>
          {t(`errors.${error.code}`, error.params)}
        </p>
      ) : table?.views[table.view]?.kind === "cards" ? (
        <BaseCards table={table} />
      ) : table?.views[table.view]?.kind === "kanban" ? (
        <BaseKanban table={table} />
      ) : table?.views[table.view]?.kind === "list" ? (
        <BaseList table={table} />
      ) : (
        table && (
          <div className={styles.scroller}>
            <table
              className={styles.table}
              style={{ width: `${tableWidth(table.columns)}px` }}
            >
              <colgroup>
                {table.columns.map((column) => (
                  <col
                    key={column.key}
                    style={{
                      width: `${column.width ?? DEFAULT_COLUMN_WIDTH}px`,
                    }}
                  />
                ))}
              </colgroup>
              <thead>
                <tr>
                  {table.columns.map((column, index) => (
                    <th
                      key={column.key}
                      scope="col"
                      aria-sort={ariaSort(sorting, index)}
                    >
                      <button
                        type="button"
                        onClick={() => setSorting(nextSorting(sorting, index))}
                      >
                        {columnLabel(column, t)}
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
                          onClick={() => toggle(group.key)}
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
                    group.rows.map((row) => (
                      <tr key={row.path}>
                        {row.cells.map((cell, index) => (
                          <td key={table.columns[index]?.key ?? index}>
                            <TableCell
                              table={table}
                              cell={cell}
                              row={row}
                              index={index}
                            />
                          </td>
                        ))}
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
        )
      )}
    </section>
  );
}

function newView(current: ViewSettingsView, name: string): ViewSettingsView {
  return {
    kind: "table",
    name,
    order: current.order,
    sort: [],
    filters: { type: "none" },
    groupBy: null,
    limit: null,
  };
}

function TableCell({
  table,
  cell,
  row,
  index,
}: {
  table: BaseTableView;
  cell: CellView;
  row: BaseRowView;
  index: number;
}) {
  const { t } = useTranslation();
  const column = table.columns[index];
  if (column && isEditable(column.key)) {
    return (
      <EditableCell
        cell={cell}
        row={row}
        columnKey={column.key}
        label={columnLabel(column, t)}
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
