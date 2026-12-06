import type { TFunction } from "i18next";
import { useTranslation } from "react-i18next";
import type { BaseColumnView } from "../../shared/bindings/BaseColumnView";
import type { BaseRowView } from "../../shared/bindings/BaseRowView";
import type { CellView } from "../../shared/bindings/CellView";
import { useVault } from "../store/vaultStore";
import { followLink } from "../ui/followLink";
import styles from "./BaseView.module.css";

export const FILE_LINK_COLUMNS = new Set([
  "file.name",
  "file.basename",
  "file.path",
]);

export function Cell({
  cell,
  row,
  opensRow,
}: {
  cell: CellView;
  row?: BaseRowView;
  opensRow: boolean;
}) {
  const { i18n } = useTranslation();
  switch (cell.type) {
    case "null":
      return null;
    case "boolean":
      return <input type="checkbox" checked={cell.value} readOnly disabled />;
    case "number":
      return <>{new Intl.NumberFormat(i18n.language).format(cell.value)}</>;
    case "date":
      return (
        <>
          {new Intl.DateTimeFormat(i18n.language, {
            dateStyle: "medium",
            timeStyle: "short",
          }).format(new Date(cell.milliseconds))}
        </>
      );
    case "list":
      return (
        <span className={styles.chips}>
          {cell.items.map((item, index) => (
            <span key={index} className={styles.chip}>
              <Cell cell={item} opensRow={false} />
            </span>
          ))}
        </span>
      );
    case "link":
      return (
        <button
          type="button"
          className={styles.link}
          onClick={() => followLink(cell.target)}
        >
          {cell.label ?? cell.target}
        </button>
      );
    case "file":
      return (
        <button
          type="button"
          className={styles.link}
          onClick={() => openFile(cell.path)}
        >
          {cell.path.slice(cell.path.lastIndexOf("/") + 1)}
        </button>
      );
    case "text":
      return opensRow && row ? (
        <button
          type="button"
          className={styles.link}
          onClick={() => openFile(row.path)}
        >
          {cell.value}
        </button>
      ) : (
        <>{cell.value}</>
      );
  }
}

export function openFile(path: string) {
  useVault.getState().select(path);
}

export function columnLabel(column: BaseColumnView, t: TFunction): string {
  if (column.displayName) {
    return column.displayName;
  }
  if (column.key.startsWith("file.")) {
    return t(`bases.properties.${column.key}`, { defaultValue: column.key });
  }
  return column.key.replace(/^(note|formula)\./, "");
}

export function isEmptyCell(cell: CellView | undefined): boolean {
  return (
    cell === undefined ||
    cell.type === "null" ||
    (cell.type === "text" && cell.value === "") ||
    (cell.type === "list" && cell.items.length === 0)
  );
}
