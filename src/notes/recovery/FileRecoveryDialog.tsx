import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { SnapshotView } from "../../shared/bindings/SnapshotView";
import dialogStyles from "../../shared/ui/Dialog.module.css";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useEditor } from "../store/editorStore";
import { useVault } from "../store/vaultStore";
import styles from "./FileRecovery.module.css";

type OpenSnapshot = { snapshot: SnapshotView; content: string };

export function FileRecoveryDialog({ onClose }: { onClose: () => void }) {
  const { t, i18n } = useTranslation();
  const entries = useVault((state) => state.entries);
  const [snapshots, setSnapshots] = useState<SnapshotView[]>([]);
  const [filter, setFilter] = useState("");
  const [note, setNote] = useState<string | null>(null);
  const [open, setOpen] = useState<OpenSnapshot | null>(null);
  const dialog = useRef<HTMLDivElement>(null);
  const format = new Intl.DateTimeFormat(i18n.language, {
    dateStyle: "medium",
    timeStyle: "short",
    timeZone: "UTC",
  });

  useEffect(() => dialog.current?.focus(), []);

  useEffect(() => {
    void reportingErrors(async () =>
      setSnapshots(await notesGateway.listSnapshots()),
    );
  }, []);

  const notes = useMemo(() => {
    const query = filter.trim().toLowerCase();
    return [...new Set(snapshots.map((snapshot) => snapshot.path))].filter(
      (path) => path.toLowerCase().includes(query),
    );
  }, [snapshots, filter]);
  const existing = useMemo(
    () => new Set(entries.map((entry) => entry.path)),
    [entries],
  );

  const show = (snapshot: SnapshotView) =>
    void reportingErrors(async () =>
      setOpen({
        snapshot,
        content: await notesGateway.readSnapshot(
          snapshot.path,
          snapshot.takenAt,
        ),
      }),
    );

  const restore = ({ snapshot, content }: OpenSnapshot) =>
    void reportingErrors(async () => {
      const vault = useVault.getState();
      if (vault.selected === snapshot.path) {
        useEditor.getState().edit(content);
        await useEditor.getState().flush();
      } else {
        await notesGateway.saveNote(snapshot.path, content);
        await vault.refresh();
        vault.select(snapshot.path);
      }
      onClose();
    });

  return (
    <div className={dialogStyles.backdrop}>
      <div
        ref={dialog}
        tabIndex={-1}
        role="dialog"
        aria-modal="true"
        aria-label={t("recovery.title")}
        className={styles.dialog}
        onKeyDown={(event) => event.key === "Escape" && onClose()}
      >
        <h2>{t("recovery.title")}</h2>
        {snapshots.length === 0 ? (
          <p className={styles.empty}>{t("recovery.empty")}</p>
        ) : (
          <div className={styles.panes}>
            <div className={styles.notes}>
              <input
                type="search"
                aria-label={t("recovery.filter")}
                placeholder={t("recovery.filter")}
                value={filter}
                onChange={(event) => setFilter(event.target.value)}
              />
              <ul>
                {notes.map((path) => (
                  <li key={path}>
                    <button
                      type="button"
                      aria-pressed={note === path}
                      onClick={() => {
                        setNote(path);
                        setOpen(null);
                      }}
                    >
                      {path}
                      {!existing.has(path) && ` · ${t("recovery.deleted")}`}
                    </button>
                  </li>
                ))}
              </ul>
            </div>
            <ul className={styles.times}>
              {snapshots
                .filter((snapshot) => snapshot.path === note)
                .map((snapshot) => (
                  <li key={snapshot.takenAt}>
                    <button
                      type="button"
                      aria-pressed={open?.snapshot === snapshot}
                      onClick={() => show(snapshot)}
                    >
                      {format.format(new Date(snapshot.takenAt))}
                    </button>
                  </li>
                ))}
            </ul>
            {open ? (
              <pre className={styles.content}>{open.content}</pre>
            ) : (
              <p className={styles.empty}>{t("recovery.choose")}</p>
            )}
          </div>
        )}
        <div className={dialogStyles.actions}>
          <button type="button" onClick={onClose}>
            {t("common.close")}
          </button>
          <button
            type="button"
            className={dialogStyles.primary}
            disabled={open === null}
            onClick={() => open && restore(open)}
          >
            {t("recovery.restore")}
          </button>
        </div>
      </div>
    </div>
  );
}
