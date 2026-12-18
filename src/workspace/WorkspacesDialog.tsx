import { useEffect, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { notesGateway } from "../notes/gateway/notesGateway";
import { flushEditors } from "../notes/store/editorStore";
import { savedLayout, useVault } from "../notes/store/vaultStore";
import type { WorkspaceListView } from "../shared/bindings/WorkspaceListView";
import dialogStyles from "../shared/ui/Dialog.module.css";
import { reportingErrors } from "../shared/ui/notificationStore";
import styles from "./WorkspacesDialog.module.css";

const EMPTY: WorkspaceListView = { names: [], active: null };

/** Obsidian's "Manage workspaces": save the open tabs and panes by name, load or delete them. */
export function WorkspacesDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const [list, setList] = useState(EMPTY);
  const [name, setName] = useState("");

  const refresh = () =>
    reportingErrors(async () => {
      const workspaces = await notesGateway.listWorkspaces();
      setList(workspaces);
      setName((current) => current || (workspaces.active ?? ""));
    });

  useEffect(() => {
    void refresh();
  }, []);

  const save = (event: FormEvent) => {
    event.preventDefault();
    const trimmed = name.trim();
    if (trimmed === "") {
      return;
    }
    void reportingErrors(async () => {
      await notesGateway.saveWorkspace(
        trimmed,
        savedLayout(useVault.getState()),
      );
      await refresh();
    });
  };

  const load = (workspace: string) => {
    onClose();
    void reportingErrors(async () => {
      await flushEditors();
      const layout = await notesGateway.loadWorkspace(workspace);
      useVault.getState().restoreLayout({
        ...layout,
        direction: layout.direction === "column" ? "column" : "row",
      });
    });
  };

  const remove = (workspace: string) =>
    void reportingErrors(async () => {
      await notesGateway.deleteWorkspace(workspace);
      await refresh();
    });

  return (
    <div className={dialogStyles.backdrop} onClick={onClose}>
      <div
        role="dialog"
        aria-modal="true"
        aria-label={t("workspaces.title")}
        className={`${dialogStyles.dialog} ${dialogStyles.body}`}
        onClick={(event) => event.stopPropagation()}
        onKeyDown={(event) => event.key === "Escape" && onClose()}
      >
        <h2>{t("workspaces.title")}</h2>
        <form className={styles.save} onSubmit={save}>
          <input
            aria-label={t("workspaces.name")}
            placeholder={t("workspaces.name")}
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
          <button type="submit" className={dialogStyles.primary}>
            {t("workspaces.save")}
          </button>
        </form>
        {list.names.length === 0 ? (
          <p>{t("workspaces.empty")}</p>
        ) : (
          <ul className={styles.list}>
            {list.names.map((workspace) => (
              <li key={workspace} className={styles.item}>
                <span className={styles.name}>
                  {workspace}
                  {workspace === list.active && (
                    <span className={styles.active}>
                      {" "}
                      · {t("workspaces.active")}
                    </span>
                  )}
                </span>
                <button type="button" onClick={() => load(workspace)}>
                  {t("workspaces.load")}
                </button>
                <button
                  type="button"
                  aria-label={t("workspaces.delete", { name: workspace })}
                  onClick={() => remove(workspace)}
                >
                  {t("workspaces.remove")}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
