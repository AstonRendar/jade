import { useTranslation } from "react-i18next";
import { bodyOf, footnotesOf } from "../editor/outline";
import { useEditor } from "../store/editorStore";
import { useReveal } from "../store/revealStore";
import styles from "./SidePanel.module.css";

export function FootnotesPanel() {
  const { t } = useTranslation();
  const draft = useEditor((state) => state.draft);
  const footnotes = footnotesOf(bodyOf(draft));
  if (footnotes.length === 0) {
    return <p className={styles.empty}>{t("footnotes.empty")}</p>;
  }
  return (
    <ul className={styles.list}>
      {footnotes.map((footnote) => (
        <li key={`${footnote.line}-${footnote.label ?? footnote.text}`}>
          <button
            type="button"
            onClick={() => useReveal.getState().reveal(footnote.line, -1)}
          >
            <strong>
              {footnote.label === null
                ? t("footnotes.inline")
                : `[^${footnote.label}]`}
            </strong>
            <span>{footnote.text}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}
