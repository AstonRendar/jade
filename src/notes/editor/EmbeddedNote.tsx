import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useVault } from "../store/vaultStore";
import styles from "./NoteView.module.css";
import { bodyOf, embeddedPart } from "./outline";
import { Preview } from "./Preview";
import { linkTargetOf, type LinkTarget } from "../ui/followLink";

type Embedded = { path: string; part: string | null };

export function EmbeddedNote({
  target,
  subpath,
  depth,
  onFollow,
}: {
  target: string;
  subpath: string | undefined;
  depth: number;
  onFollow: (target: string, where: LinkTarget) => void;
}) {
  const { t } = useTranslation();
  const entries = useVault((state) => state.entries);
  const [embedded, setEmbedded] = useState<Embedded | null>(null);

  useEffect(() => {
    let current = true;
    void reportingErrors(async () => {
      const [resolved] = await notesGateway.resolveLinks([target]);
      if (!resolved?.path) {
        return;
      }
      const content = await notesGateway.readNote(resolved.path);
      if (current) {
        setEmbedded({
          path: resolved.path,
          part: embeddedPart(bodyOf(content), subpath),
        });
      }
    });
    return () => {
      current = false;
    };
  }, [target, subpath, entries]);

  if (embedded === null) {
    return null;
  }
  const reference = subpath ? `${target}#${subpath}` : target;
  return (
    <div className={styles.embeddedNote}>
      <button
        type="button"
        className={styles.embeddedTitle}
        onClick={(event) => onFollow(reference, linkTargetOf(event))}
      >
        {subpath ? `${target} › ${subpath}` : target}
      </button>
      {embedded.part === null ? (
        <p className={styles.embeddedMissing}>
          {t("embeds.missing", { name: reference })}
        </p>
      ) : (
        <Preview
          path={embedded.path}
          source={embedded.part}
          onFollow={onFollow}
          depth={depth + 1}
        />
      )}
    </div>
  );
}
