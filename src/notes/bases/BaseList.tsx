import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import { Cell, isEmptyCell, openFile } from "./BaseCell";
import styles from "./BaseLayouts.module.css";

export function BaseList({ table }: { table: BaseTableView }) {
  return (
    <div className={styles.scroller}>
      <ul className={styles.list}>
        {table.rows.map((row) => {
          const [title, ...rest] = row.cells;
          return (
            <li key={row.path}>
              <button
                type="button"
                className={styles.listTitle}
                onClick={() => openFile(row.path)}
              >
                {title ? <Cell cell={title} opensRow={false} /> : row.path}
              </button>
              {rest.map((cell, index) =>
                isEmptyCell(cell) ? null : (
                  <span
                    key={table.columns[index + 1]?.key ?? index}
                    className={styles.listValue}
                  >
                    <Cell cell={cell} opensRow={false} />
                  </span>
                ),
              )}
            </li>
          );
        })}
      </ul>
    </div>
  );
}
