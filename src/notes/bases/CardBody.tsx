import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { BaseRowView } from "../../shared/bindings/BaseRowView";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import { Cell, columnLabel, isEmptyCell, openFile } from "./BaseCell";
import styles from "./BaseLayouts.module.css";

export function CardBody({
  table,
  row,
  children,
}: {
  table: BaseTableView;
  row: BaseRowView;
  children?: ReactNode;
}) {
  const { t } = useTranslation();
  const [title, ...rest] = row.cells;
  return (
    <div className={styles.cardBody}>
      <button
        type="button"
        className={styles.cardTitle}
        onClick={() => openFile(row.path)}
      >
        {title ? <Cell cell={title} opensRow={false} /> : row.path}
      </button>
      <dl className={styles.cardProperties}>
        {rest.map((cell, index) => {
          const column = table.columns[index + 1];
          if (!column || isEmptyCell(cell)) {
            return null;
          }
          return (
            <div key={column.key}>
              <dt>{columnLabel(column, t)}</dt>
              <dd>
                <Cell cell={cell} opensRow={false} />
              </dd>
            </div>
          );
        })}
      </dl>
      {children}
    </div>
  );
}
