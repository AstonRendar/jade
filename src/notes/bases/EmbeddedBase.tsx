import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { EmbeddedBaseView } from "../../shared/bindings/EmbeddedBaseView";
import { notesGateway } from "../gateway/notesGateway";
import { BaseView } from "./BaseView";
import styles from "./BaseView.module.css";

type EmbeddedBaseProps = {
  note: string;
  file?: string;
  code?: string;
  view?: string;
};

export function EmbeddedBase({ note, file, code, view }: EmbeddedBaseProps) {
  const { t } = useTranslation();
  const [resolved, setResolved] = useState<string | null | undefined>();

  useEffect(() => {
    if (file === undefined) {
      return;
    }
    let current = true;
    notesGateway.resolveFiles([file]).then(
      ([link]) => current && setResolved(link?.path ?? null),
      () => current && setResolved(null),
    );
    return () => {
      current = false;
    };
  }, [file]);

  const embed = useMemo<EmbeddedBaseView | null>(() => {
    if (code !== undefined) {
      return { code };
    }
    return resolved ? { file: resolved } : null;
  }, [code, resolved]);

  if (resolved === null) {
    return (
      <p role="alert" className={styles.error}>
        {t("errors.not_found", { path: file })}
      </p>
    );
  }
  return embed && <BaseView path={note} embed={embed} initialView={view} />;
}
