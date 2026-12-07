import { useState } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import { platformGateway } from "../../shared/gateway/platformGateway";
import { DialogFrame } from "../../shared/ui/Dialog";
import dialogStyles from "../../shared/ui/Dialog.module.css";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { Preview } from "../editor/Preview";
import styles from "./ExportPdfDialog.module.css";
import {
  MARGINS,
  ORIENTATIONS,
  PAGE_SIZES,
  pageStyle,
  type PageOptions,
} from "./pageStyle";

type ExportPdfDialogProps = {
  path: string;
  source: string;
  onClose: () => void;
};

export function ExportPdfDialog({
  path,
  source,
  onClose,
}: ExportPdfDialogProps) {
  const { t } = useTranslation();
  const [options, setOptions] = useState<PageOptions>({
    size: "A4",
    orientation: "portrait",
    margin: "normal",
  });
  const [withTitle, setWithTitle] = useState(true);
  const title = path.slice(path.lastIndexOf("/") + 1).replace(/\.md$/i, "");

  const choice = <K extends keyof PageOptions>(
    key: K,
    title: string,
    values: readonly PageOptions[K][],
    label: (value: PageOptions[K]) => string,
  ) => (
    <label className={styles.field}>
      {title}
      <select
        value={options[key]}
        onChange={(event) =>
          setOptions({
            ...options,
            [key]: event.target.value as PageOptions[K],
          })
        }
      >
        {values.map((value) => (
          <option key={value} value={value}>
            {label(value)}
          </option>
        ))}
      </select>
    </label>
  );

  return (
    <>
      <DialogFrame title={t("exportPdf.title")} onCancel={onClose}>
        <div className={dialogStyles.body}>
          {choice("size", t("exportPdf.size"), PAGE_SIZES, (size) => size)}
          {choice(
            "orientation",
            t("exportPdf.orientation"),
            ORIENTATIONS,
            (value) => t(`exportPdf.orientations.${value}`),
          )}
          {choice("margin", t("exportPdf.margin"), MARGINS, (value) =>
            t(`exportPdf.margins.${value}`),
          )}
          <label className={styles.check}>
            <input
              type="checkbox"
              checked={withTitle}
              onChange={(event) => setWithTitle(event.target.checked)}
            />
            {t("exportPdf.includeTitle")}
          </label>
          <div className={dialogStyles.actions}>
            <button type="button" onClick={onClose}>
              {t("common.cancel")}
            </button>
            <button
              type="button"
              className={dialogStyles.primary}
              onClick={() =>
                void reportingErrors(() => platformGateway.print())
              }
            >
              {t("exportPdf.export")}
            </button>
          </div>
        </div>
      </DialogFrame>
      {createPortal(
        <div data-print-root className={styles.page}>
          <style>{pageStyle(options)}</style>
          {withTitle && <h1>{title}</h1>}
          <Preview path={path} source={source} onFollow={() => {}} />
        </div>,
        document.body,
      )}
    </>
  );
}
