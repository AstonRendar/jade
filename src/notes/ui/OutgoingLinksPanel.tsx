import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ResolvedLinkView } from "../../shared/bindings/ResolvedLinkView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { bodyOf, linkTargetsOf } from "../editor/outline";
import { notesGateway } from "../gateway/notesGateway";
import { useEditor } from "../store/editorStore";
import { useVault } from "../store/vaultStore";
import { followLink } from "./followLink";
import styles from "./SidePanel.module.css";

export function OutgoingLinksPanel() {
  const { t } = useTranslation();
  const draft = useEditor((state) => state.draft);
  const entries = useVault((state) => state.entries);
  const [links, setLinks] = useState<ResolvedLinkView[]>([]);
  const key = linkTargetsOf(bodyOf(draft)).join("\n");

  useEffect(() => {
    const targets = key === "" ? [] : key.split("\n");
    void reportingErrors(async () =>
      setLinks(
        targets.length === 0 ? [] : await notesGateway.resolveLinks(targets),
      ),
    );
  }, [key, entries]);

  if (links.length === 0) {
    return <p className={styles.empty}>{t("outgoing.empty")}</p>;
  }
  const resolved = links.filter((link) => link.path !== null);
  const unresolved = links.filter((link) => link.path === null);
  return (
    <>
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
    </>
  );
}
