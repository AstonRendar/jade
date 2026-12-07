import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { notesGateway } from "../../notes/gateway/notesGateway";
import { useEditor } from "../../notes/store/editorStore";
import { useVault } from "../../notes/store/vaultStore";
import dialogStyles from "../../shared/ui/Dialog.module.css";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { diffLines, mergeHunks, type Choice } from "../merge/conflictMerge";
import styles from "./ConflictMerge.module.css";

type ConflictMergeDialogProps = {
  original: string;
  copy: string;
  copyContent: string;
  onClose: () => void;
};

const CHOICES: Choice[] = ["ours", "theirs", "both"];

export function ConflictMergeDialog({
  original,
  copy,
  copyContent,
  onClose,
}: ConflictMergeDialogProps) {
  const { t } = useTranslation();
  const [originalContent, setOriginalContent] = useState<string | null>(null);
  const [choices, setChoices] = useState<Choice[]>([]);

  useEffect(() => {
    void reportingErrors(async () =>
      setOriginalContent(await notesGateway.readNote(original)),
    );
  }, [original]);

  const hunks = useMemo(
    () =>
      originalContent === null ? [] : diffLines(originalContent, copyContent),
    [originalContent, copyContent],
  );

  const save = () =>
    void reportingErrors(async () => {
      await useEditor.getState().flush();
      await notesGateway.saveNote(original, mergeHunks(hunks, choices));
      useVault.getState().select(original);
      await useVault.getState().remove(copy);
      onClose();
    });

  let change = 0;
  return (
    <div className={dialogStyles.backdrop}>
      <div
        role="dialog"
        aria-modal="true"
        aria-label={t("conflicts.title")}
        className={styles.dialog}
        onKeyDown={(event) => event.key === "Escape" && onClose()}
      >
        <h2>{t("conflicts.title")}</h2>
        <div className={styles.columns}>
          <span>{t("conflicts.ours")}</span>
          <span>{t("conflicts.theirs")}</span>
        </div>
        <div className={styles.hunks}>
          {hunks.map((hunk, index) => {
            if (hunk.kind === "same") {
              return (
                <pre key={index} className={styles.same}>
                  {hunk.lines.join("\n")}
                </pre>
              );
            }
            const at = change++;
            const chosen = choices[at] ?? "ours";
            const label = t("conflicts.change", { number: at + 1 });
            return (
              <fieldset
                key={index}
                className={styles.change}
                aria-label={label}
              >
                <div className={styles.columns}>
                  <pre className={styles.ours}>{hunk.ours.join("\n")}</pre>
                  <pre className={styles.theirs}>{hunk.theirs.join("\n")}</pre>
                </div>
                <div role="radiogroup" className={styles.choices}>
                  {CHOICES.map((choice) => (
                    <label key={choice}>
                      <input
                        type="radio"
                        name={`change-${at}`}
                        checked={chosen === choice}
                        onChange={() =>
                          setChoices((current) => {
                            const next = [...current];
                            next[at] = choice;
                            return next;
                          })
                        }
                      />
                      {t(`conflicts.choice.${choice}`)}
                    </label>
                  ))}
                </div>
              </fieldset>
            );
          })}
        </div>
        <div className={dialogStyles.actions}>
          <button type="button" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button
            type="button"
            className={dialogStyles.primary}
            disabled={originalContent === null}
            onClick={save}
          >
            {t("conflicts.save")}
          </button>
        </div>
      </div>
    </div>
  );
}
