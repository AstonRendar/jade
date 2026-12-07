import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { BacklinkView } from "../../shared/bindings/BacklinkView";
import type { MentionView } from "../../shared/bindings/MentionView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useEditor } from "../store/editorStore";
import { useVault } from "../store/vaultStore";
import styles from "./SidePanel.module.css";

export function BacklinksPanel({ path }: { path: string }) {
  const { t } = useTranslation();
  const entries = useVault((state) => state.entries);
  const [backlinks, setBacklinks] = useState<BacklinkView[]>([]);
  const [mentions, setMentions] = useState<MentionView[]>([]);
  const [version, setVersion] = useState(0);

  useEffect(() => {
    void reportingErrors(async () => {
      setBacklinks(await notesGateway.findBacklinks(path));
      setMentions(await notesGateway.findUnlinkedMentions(path));
    });
  }, [path, entries, version]);

  const link = (mention: MentionView) =>
    void reportingErrors(async () => {
      await useEditor.getState().flush();
      await notesGateway.linkMention(mention.source, path, mention.start);
      await useEditor.getState().reloadIfChanged([mention.source]);
      setVersion((current) => current + 1);
    });

  return (
    <>
      {backlinks.length === 0 ? (
        <p className={styles.empty}>{t("navigation.noBacklinks")}</p>
      ) : (
        <ul className={styles.list}>
          {backlinks.map((backlink) => (
            <li key={`${backlink.source}:${backlink.line}`}>
              <button
                type="button"
                onClick={() => useVault.getState().select(backlink.source)}
              >
                <strong>{backlink.source}</strong>
                <span>{backlink.text}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
      {mentions.length > 0 && (
        <details>
          <summary className={styles.heading}>
            {t("navigation.unlinkedMentions", { count: mentions.length })}
          </summary>
          <ul className={styles.list}>
            {mentions.map((mention) => (
              <li
                key={`${mention.source}:${mention.start}`}
                className={styles.mention}
              >
                <button
                  type="button"
                  onClick={() => useVault.getState().select(mention.source)}
                >
                  <strong>{mention.source}</strong>
                  <span>{mention.text}</span>
                </button>
                <button
                  type="button"
                  className={styles.linkButton}
                  onClick={() => link(mention)}
                >
                  {t("navigation.linkMention")}
                </button>
              </li>
            ))}
          </ul>
        </details>
      )}
    </>
  );
}
