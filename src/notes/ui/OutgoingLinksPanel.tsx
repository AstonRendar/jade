import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { EntryView } from "../../shared/bindings/EntryView";
import type { OutgoingMentionView } from "../../shared/bindings/OutgoingMentionView";
import type { ResolvedLinkView } from "../../shared/bindings/ResolvedLinkView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { bodyOf, linkTargetsOf } from "../editor/outline";
import { notesGateway } from "../gateway/notesGateway";
import { useEditor } from "../store/editorStore";
import { useVault } from "../store/vaultStore";
import { followLink } from "./followLink";
import styles from "./SidePanel.module.css";

const MENTIONS_DELAY_MS = 400;

export function OutgoingLinksPanel() {
  const { t } = useTranslation();
  const draft = useEditor((state) => state.draft);
  const path = useEditor((state) => state.path);
  const entries = useVault((state) => state.entries);
  const [links, setLinks] = useState<ResolvedLinkView[]>([]);
  const key = linkTargetsOf(bodyOf(draft)).join("\n");

  useEffect(() => {
    const targets = key === "" ? [] : key.split("\n");
    void reportingErrors(async () =>
      setLinks(
        targets.length === 0
          ? []
          : await notesGateway.resolveLinks(targets, path),
      ),
    );
  }, [key, entries, path]);

  const mentions = useOutgoingMentions(path, draft, entries);
  const resolved = links.filter((link) => link.path !== null);
  const unresolved = links.filter((link) => link.path === null);
  return (
    <>
      {links.length === 0 && (
        <p className={styles.empty}>{t("outgoing.empty")}</p>
      )}
      <ul className={styles.list}>
        {resolved.map((link) => (
          <li key={link.target}>
            <button
              type="button"
              onClick={() => useVault.getState().select(link.path as string)}
            >
              <strong>{link.target}</strong>
              <span>{link.path}</span>
            </button>
          </li>
        ))}
      </ul>
      {unresolved.length > 0 && (
        <>
          <h3 className={styles.heading}>{t("outgoing.unresolved")}</h3>
          <ul className={styles.list}>
            {unresolved.map((link) => (
              <li key={link.target}>
                <button
                  type="button"
                  className={styles.unresolved}
                  onClick={() => followLink(link.target)}
                >
                  {link.target}
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
      {mentions.length > 0 && (
        <details>
          <summary className={styles.heading}>
            {t("navigation.unlinkedMentions", { count: mentions.length })}
          </summary>
          <ul className={styles.list}>
            {mentions.map((mention) => (
              <li key={mention.start} className={styles.mention}>
                <button
                  type="button"
                  onClick={() => useVault.getState().select(mention.target)}
                >
                  <strong>{mention.text}</strong>
                  <span>{mention.target}</span>
                </button>
                <button
                  type="button"
                  className={styles.linkButton}
                  onClick={() => linkMention(mention)}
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

function useOutgoingMentions(
  path: string | null,
  draft: string,
  entries: EntryView[],
): OutgoingMentionView[] {
  const [mentions, setMentions] = useState<OutgoingMentionView[]>([]);

  useEffect(() => {
    if (path === null) {
      return;
    }
    const timer = setTimeout(() => {
      void reportingErrors(async () =>
        setMentions(await notesGateway.findOutgoingMentions(path, draft)),
      );
    }, MENTIONS_DELAY_MS);
    return () => clearTimeout(timer);
  }, [path, draft, entries]);

  return path === null ? [] : mentions;
}

function linkMention(mention: OutgoingMentionView) {
  const { draft, edit } = useEditor.getState();
  if (draft.slice(mention.start, mention.end) === mention.text) {
    edit(
      draft.slice(0, mention.start) + mention.link + draft.slice(mention.end),
    );
  }
}
