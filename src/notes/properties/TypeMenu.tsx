import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { PropertyTypeView } from "../../shared/bindings/PropertyTypeView";
import styles from "./PropertiesPanel.module.css";
import type { PropertyKind } from "./propertyKind";

export function TypeMenu({
  name,
  kind,
  onChoose,
}: {
  name: string;
  kind: PropertyTypeView;
  onChoose: (kind: PropertyTypeView) => void;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <span
      className={styles.typeMenu}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          setOpen(false);
        }
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          setOpen(false);
        }
      }}
    >
      <button
        type="button"
        className={`${styles.icon} ${styles.typeButton}`}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t("properties.typeOf", {
          name,
          type: t(`properties.types.${kind}`),
        })}
        title={t(`properties.types.${kind}`)}
        onClick={() => setOpen(!open)}
      >
        {ICONS[kind]}
      </button>
      {open && (
        <span role="menu" className={styles.types}>
          {ASSIGNABLE_TYPES.map((type) => (
            <button
              key={type}
              type="button"
              role="menuitemradio"
              aria-checked={type === kind}
              onClick={() => {
                setOpen(false);
                if (type !== kind) {
                  onChoose(type);
                }
              }}
            >
              <span className={styles.icon} aria-hidden="true">
                {ICONS[type]}
              </span>
              {t(`properties.types.${type}`)}
            </button>
          ))}
        </span>
      )}
    </span>
  );
}

export const ASSIGNABLE_TYPES: PropertyTypeView[] = [
  "text",
  "list",
  "number",
  "checkbox",
  "date",
  "dateTime",
];

export function isAssignable(kind: PropertyKind): kind is PropertyTypeView {
  return (ASSIGNABLE_TYPES as PropertyKind[]).includes(kind);
}

export const ICONS: Record<PropertyKind, string> = {
  text: "≡",
  list: "☰",
  number: "#",
  checkbox: "☑",
  date: "▦",
  dateTime: "◷",
  tags: "⌗",
  aliases: "↪",
  object: "{}",
};
