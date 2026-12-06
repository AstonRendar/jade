import { useTranslation } from "react-i18next";
import { bodyOf, headingsOf } from "../editor/outline";
import { useEditor } from "../store/editorStore";
import { useReveal } from "../store/revealStore";
import styles from "./SidePanel.module.css";

export function OutlinePanel() {
  const { t } = useTranslation();
  const draft = useEditor((state) => state.draft);
  const headings = headingsOf(bodyOf(draft));
  if (headings.length === 0) {
    return <p className={styles.empty}>{t("outline.empty")}</p>;
  }
  const top = Math.min(...headings.map((heading) => heading.level));
  return (
    <ul className={styles.list}>
      {headings.map((heading, index) => (
        <li key={`${heading.line}-${heading.text}`}>
          <button
            type="button"
            className={styles.outlineItem}
            style={{
              paddingInlineStart: `${(heading.level - top) * 14 + 8}px`,
            }}
            onClick={() => useReveal.getState().reveal(heading.line, index)}
          >
            {heading.text}
          </button>
        </li>
      ))}
    </ul>
  );
}
