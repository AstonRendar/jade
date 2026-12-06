import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { PropertySummaryView } from "../../shared/bindings/PropertySummaryView";
import type { PropertyTypeView } from "../../shared/bindings/PropertyTypeView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { usePropertyCatalog } from "../store/propertyStore";
import styles from "./PropertiesView.module.css";
import { ICONS, isAssignable, TypeMenu } from "./TypeMenu";

export function PropertiesView() {
  const catalog = usePropertyCatalog((state) => state.catalog);

  useEffect(() => {
    void reportingErrors(() => usePropertyCatalog.getState().load());
  }, []);

  const changing = (change: () => Promise<unknown>) =>
    void reportingErrors(async () => {
      await change();
      await usePropertyCatalog.getState().load();
    });

  return (
    <ul className={styles.list}>
      {[...catalog]
        .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name))
        .map((summary) => (
          <PropertyRow
            key={summary.name}
            summary={summary}
            onRename={(to) =>
              changing(() => notesGateway.renameProperty(summary.name, to))
            }
            onChangeType={(kind: PropertyTypeView) =>
              changing(() => notesGateway.setPropertyType(summary.name, kind))
            }
          />
        ))}
    </ul>
  );
}

function PropertyRow({
  summary,
  onRename,
  onChangeType,
}: {
  summary: PropertySummaryView;
  onRename: (to: string) => void;
  onChangeType: (kind: PropertyTypeView) => void;
}) {
  const { t } = useTranslation();
  const [renaming, setRenaming] = useState(false);
  const commit = (to: string) => {
    setRenaming(false);
    const name = to.trim();
    if (name !== "" && name !== summary.name) {
      onRename(name);
    }
  };
  return (
    <li className={styles.row}>
      {isAssignable(summary.kind) ? (
        <TypeMenu
          name={summary.name}
          kind={summary.kind}
          onChoose={onChangeType}
        />
      ) : (
        <span className={styles.icon} aria-hidden="true">
          {ICONS[summary.kind]}
        </span>
      )}
      {renaming ? (
        <input
          className={styles.name}
          autoFocus
          aria-label={t("properties.name")}
          defaultValue={summary.name}
          onBlur={(event) => commit(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              commit(event.currentTarget.value);
            } else if (event.key === "Escape") {
              setRenaming(false);
            }
          }}
        />
      ) : (
        <span
          className={styles.name}
          title={t("properties.renameHint")}
          onDoubleClick={() => setRenaming(true)}
        >
          {summary.name}
        </span>
      )}
      <span className={styles.count}>{summary.count}</span>
    </li>
  );
}
