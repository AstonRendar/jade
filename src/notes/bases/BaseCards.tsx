import { useEffect } from "react";
import type { BaseTableView } from "../../shared/bindings/BaseTableView";
import type { CellView } from "../../shared/bindings/CellView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { useImages } from "../store/imageStore";
import { CardBody } from "./CardBody";
import styles from "./BaseLayouts.module.css";

const DEFAULT_CARD_SIZE = 200;
const DEFAULT_ASPECT_RATIO = 0.5;

export function BaseCards({ table }: { table: BaseTableView }) {
  const urls = useImages((state) => state.urls);
  const targets = table.rows.flatMap((row) => imageTarget(row.image) ?? []);
  const key = targets.join("\n");

  useEffect(() => {
    if (key !== "") {
      void reportingErrors(() => useImages.getState().resolve(key.split("\n")));
    }
  }, [key]);

  const { cards } = table;
  return (
    <div className={styles.scroller}>
      <div
        className={styles.cards}
        style={{
          gridTemplateColumns: `repeat(auto-fill, minmax(${cards.size ?? DEFAULT_CARD_SIZE}px, 1fr))`,
        }}
      >
        {table.rows.map((row) => {
          const target = imageTarget(row.image);
          const url = target ? urls[target] : null;
          return (
            <article key={row.path} className={styles.card}>
              {target !== null && (
                <div
                  className={styles.cover}
                  style={{
                    aspectRatio: `1 / ${cards.aspectRatio ?? DEFAULT_ASPECT_RATIO}`,
                  }}
                >
                  {url && (
                    <img
                      src={url}
                      alt={target ?? ""}
                      style={{
                        objectFit: cards.fitContain ? "contain" : "cover",
                      }}
                    />
                  )}
                </div>
              )}
              <CardBody table={table} row={row} />
            </article>
          );
        })}
      </div>
    </div>
  );
}

function imageTarget(cell: CellView): string | null {
  switch (cell.type) {
    case "link":
      return cell.target;
    case "file":
      return cell.path;
    case "text":
      return cell.value === "" ? null : cell.value;
    case "list":
      return cell.items[0] ? imageTarget(cell.items[0]) : null;
    default:
      return null;
  }
}
