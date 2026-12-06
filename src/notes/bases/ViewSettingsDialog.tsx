import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import type { FilterSettingsView } from "../../shared/bindings/FilterSettingsView";
import type { SortSettingView } from "../../shared/bindings/SortSettingView";
import type { ViewSettingsView } from "../../shared/bindings/ViewSettingsView";
import dialogStyles from "../../shared/ui/Dialog.module.css";
import { DialogFrame } from "../../shared/ui/Dialog";
import { columnLabel } from "./BaseCell";
import styles from "./ViewSettingsDialog.module.css";

const KINDS = ["table", "cards", "list", "kanban"] as const;

type ViewSettingsDialogProps = {
  title: string;
  initial: ViewSettingsView;
  properties: string[];
  displayNames: Record<string, string>;
  canDelete: boolean;
  onSave: (settings: ViewSettingsView) => void;
  onDuplicate?: () => void;
  onDelete?: () => void;
  onCancel: () => void;
};

export function ViewSettingsDialog({
  title,
  initial,
  properties,
  displayNames,
  canDelete,
  onSave,
  onDuplicate,
  onDelete,
  onCancel,
}: ViewSettingsDialogProps) {
  const { t } = useTranslation();
  const [settings, setSettings] = useState(initial);
  const change = (fields: Partial<ViewSettingsView>) =>
    setSettings({ ...settings, ...fields });
  const label = (key: string) =>
    columnLabel(
      { key, displayName: displayNames[key] ?? null, width: null },
      t,
    );
  const choices = Array.from(new Set([...settings.order, ...properties]));
  const unused = choices.filter((key) => !settings.order.includes(key));

  const submit = (event: FormEvent) => {
    event.preventDefault();
    onSave({ ...settings, name: settings.name.trim() });
  };

  return (
    <DialogFrame title={title} onCancel={onCancel}>
      <form onSubmit={submit} className={`${dialogStyles.body} ${styles.form}`}>
        <label>
          {t("bases.settings.name")}
          <input
            autoFocus
            value={settings.name}
            onChange={(event) => change({ name: event.target.value })}
          />
        </label>
        <label>
          {t("bases.settings.type")}
          <select
            value={settings.kind}
            onChange={(event) => change({ kind: event.target.value })}
          >
            {KINDS.map((kind) => (
              <option key={kind} value={kind}>
                {t(`bases.kinds.${kind}`)}
              </option>
            ))}
          </select>
        </label>
        <fieldset>
          <legend>{t("bases.settings.columns")}</legend>
          <ul className={styles.rows}>
            {settings.order.map((key, index) => (
              <li key={key}>
                <span>{label(key)}</span>
                <button
                  type="button"
                  aria-label={t("bases.settings.moveUp", { name: label(key) })}
                  disabled={index === 0}
                  onClick={() =>
                    change({ order: moved(settings.order, index, -1) })
                  }
                >
                  ↑
                </button>
                <button
                  type="button"
                  aria-label={t("bases.settings.moveDown", {
                    name: label(key),
                  })}
                  disabled={index === settings.order.length - 1}
                  onClick={() =>
                    change({ order: moved(settings.order, index, 1) })
                  }
                >
                  ↓
                </button>
                <button
                  type="button"
                  aria-label={t("bases.settings.remove", { name: label(key) })}
                  onClick={() =>
                    change({
                      order: settings.order.filter((item) => item !== key),
                    })
                  }
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
          {unused.length > 0 && (
            <select
              aria-label={t("bases.settings.addColumn")}
              value=""
              onChange={(event) =>
                change({ order: [...settings.order, event.target.value] })
              }
            >
              <option value="">{t("bases.settings.addColumn")}</option>
              {unused.map((key) => (
                <option key={key} value={key}>
                  {label(key)}
                </option>
              ))}
            </select>
          )}
        </fieldset>
        <fieldset>
          <legend>{t("bases.settings.sort")}</legend>
          {settings.sort.map((key, index) => (
            <SortRow
              key={index}
              setting={key}
              choices={choices}
              label={label}
              onChange={(next) =>
                change({
                  sort: settings.sort.map((item, position) =>
                    position === index ? next : item,
                  ),
                })
              }
              onRemove={() =>
                change({
                  sort: settings.sort.filter(
                    (_, position) => position !== index,
                  ),
                })
              }
            />
          ))}
          <button
            type="button"
            onClick={() =>
              change({
                sort: [
                  ...settings.sort,
                  { property: choices[0] ?? "file.name", descending: false },
                ],
              })
            }
          >
            {t("bases.settings.addSort")}
          </button>
        </fieldset>
        <fieldset>
          <legend>{t("bases.settings.groupBy")}</legend>
          {settings.groupBy ? (
            <SortRow
              setting={settings.groupBy}
              choices={choices}
              label={label}
              onChange={(groupBy) => change({ groupBy })}
              onRemove={() => change({ groupBy: null })}
            />
          ) : (
            <button
              type="button"
              onClick={() =>
                change({
                  groupBy: {
                    property: choices[0] ?? "file.name",
                    descending: false,
                  },
                })
              }
            >
              {t("bases.settings.addGroup")}
            </button>
          )}
        </fieldset>
        <Filters
          filters={settings.filters}
          onChange={(filters) => change({ filters })}
        />
        <label>
          {t("bases.settings.limit")}
          <input
            type="number"
            min={1}
            value={settings.limit ?? ""}
            onChange={(event) =>
              change({
                limit:
                  event.target.value === "" ? null : Number(event.target.value),
              })
            }
          />
        </label>
        <div className={dialogStyles.actions}>
          {onDelete && canDelete && (
            <button
              type="button"
              className={dialogStyles.danger}
              onClick={onDelete}
            >
              {t("bases.settings.delete")}
            </button>
          )}
          {onDuplicate && (
            <button type="button" onClick={onDuplicate}>
              {t("bases.settings.duplicate")}
            </button>
          )}
          <button type="button" onClick={onCancel}>
            {t("common.cancel")}
          </button>
          <button type="submit" className={dialogStyles.primary}>
            {t("bases.settings.save")}
          </button>
        </div>
      </form>
    </DialogFrame>
  );
}

function SortRow({
  setting,
  choices,
  label,
  onChange,
  onRemove,
}: {
  setting: SortSettingView;
  choices: string[];
  label: (key: string) => string;
  onChange: (setting: SortSettingView) => void;
  onRemove: () => void;
}) {
  const { t } = useTranslation();
  return (
    <div className={styles.row}>
      <select
        aria-label={t("bases.settings.property")}
        value={setting.property}
        onChange={(event) =>
          onChange({ ...setting, property: event.target.value })
        }
      >
        {choices.map((key) => (
          <option key={key} value={key}>
            {label(key)}
          </option>
        ))}
      </select>
      <select
        aria-label={t("bases.settings.direction")}
        value={setting.descending ? "desc" : "asc"}
        onChange={(event) =>
          onChange({ ...setting, descending: event.target.value === "desc" })
        }
      >
        <option value="asc">{t("bases.settings.ascending")}</option>
        <option value="desc">{t("bases.settings.descending")}</option>
      </select>
      <button
        type="button"
        aria-label={t("bases.settings.remove", {
          name: label(setting.property),
        })}
        onClick={onRemove}
      >
        ×
      </button>
    </div>
  );
}

function Filters({
  filters,
  onChange,
}: {
  filters: FilterSettingsView;
  onChange: (filters: FilterSettingsView) => void;
}) {
  const { t } = useTranslation();
  if (filters.type === "complex") {
    return (
      <fieldset>
        <legend>{t("bases.settings.filters")}</legend>
        <p>{t("bases.settings.complexFilters")}</p>
      </fieldset>
    );
  }
  const conditions = filters.type === "none" ? [] : filters.conditions;
  const any = filters.type === "any";
  const update = (next: string[], matchesAny = any) =>
    onChange(
      next.length === 0
        ? { type: "none" }
        : { type: matchesAny ? "any" : "all", conditions: next },
    );
  return (
    <fieldset>
      <legend>{t("bases.settings.filters")}</legend>
      {conditions.length > 1 && (
        <select
          aria-label={t("bases.settings.match")}
          value={any ? "any" : "all"}
          onChange={(event) => update(conditions, event.target.value === "any")}
        >
          <option value="all">{t("bases.settings.matchAll")}</option>
          <option value="any">{t("bases.settings.matchAny")}</option>
        </select>
      )}
      {conditions.map((condition, index) => (
        <div key={index} className={styles.row}>
          <input
            aria-label={t("bases.settings.condition", { number: index + 1 })}
            value={condition}
            placeholder='tipo == "personaje"'
            onChange={(event) =>
              update(
                conditions.map((item, position) =>
                  position === index ? event.target.value : item,
                ),
              )
            }
          />
          <button
            type="button"
            aria-label={t("bases.settings.removeCondition", {
              number: index + 1,
            })}
            onClick={() =>
              update(conditions.filter((_, position) => position !== index))
            }
          >
            ×
          </button>
        </div>
      ))}
      <button type="button" onClick={() => update([...conditions, ""])}>
        {t("bases.settings.addCondition")}
      </button>
    </fieldset>
  );
}

function moved(items: string[], index: number, offset: number): string[] {
  const next = [...items];
  const [item] = next.splice(index, 1);
  if (item !== undefined) {
    next.splice(index + offset, 0, item);
  }
  return next;
}
