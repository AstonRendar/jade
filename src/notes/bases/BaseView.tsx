import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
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
import { BaseTable, type Sorting } from "./BaseTable";
import { BASE_EXTENSION } from "./isBase";
import { ViewSettingsDialog } from "./ViewSettingsDialog";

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
          <BaseTable
            table={table}
            sorting={sorting}
            onSort={setSorting}
            collapsed={collapsed}
            onToggle={toggle}
          />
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
