import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { useFilesAndLinks } from "../notes/store/filesAndLinksStore";
import type { FilesAndLinksView } from "../shared/bindings/FilesAndLinksView";
import dialogStyles from "../shared/ui/Dialog.module.css";
import { reportingErrors } from "../shared/ui/notificationStore";
import styles from "./SettingsDialog.module.css";

export function FilesAndLinksDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const [settings, setSettings] = useState<FilesAndLinksView>(() =>
    savedSettings(),
  );
  const [excluded, setExcluded] = useState(settings.excluded.join("\n"));

  const edit = (changes: Partial<FilesAndLinksView>) =>
    setSettings((current) => ({ ...current, ...changes }));

  const save = (event: FormEvent) => {
    event.preventDefault();
    onClose();
    void reportingErrors(() =>
      useFilesAndLinks.getState().change({
        ...settings,
        excluded: excluded
          .split("\n")
          .map((filter) => filter.trim())
          .filter((filter) => filter !== ""),
      }),
    );
  };

  return (
    <div className={dialogStyles.backdrop} onClick={onClose}>
      <form
        role="dialog"
        aria-modal="true"
        aria-label={t("filesAndLinks.title")}
        className={`${dialogStyles.dialog} ${styles.settings}`}
        onClick={(event) => event.stopPropagation()}
        onKeyDown={(event) => event.key === "Escape" && onClose()}
        onSubmit={save}
      >
        <h2>{t("filesAndLinks.title")}</h2>
        <label>
          {t("filesAndLinks.newFileLocation")}
          <select
            value={settings.newFileLocation}
            onChange={(event) => edit({ newFileLocation: event.target.value })}
          >
            <option value="root">{t("filesAndLinks.locationRoot")}</option>
            <option value="current">
              {t("filesAndLinks.locationCurrent")}
            </option>
            <option value="folder">{t("filesAndLinks.locationFolder")}</option>
          </select>
        </label>
        {settings.newFileLocation === "folder" && (
          <label>
            {t("filesAndLinks.newFileFolder")}
            <input
              value={settings.newFileFolder}
              required
              onChange={(event) => edit({ newFileFolder: event.target.value })}
            />
          </label>
        )}
        <label>
          {t("filesAndLinks.linkFormat")}
          <select
            value={settings.linkFormat}
            onChange={(event) => edit({ linkFormat: event.target.value })}
          >
            <option value="shortest">{t("filesAndLinks.linkShortest")}</option>
            <option value="relative">{t("filesAndLinks.linkRelative")}</option>
            <option value="absolute">{t("filesAndLinks.linkAbsolute")}</option>
          </select>
        </label>
        <label className={styles.check}>
          <input
            type="checkbox"
            checked={!settings.markdownLinks}
            onChange={(event) => edit({ markdownLinks: !event.target.checked })}
          />
          {t("filesAndLinks.wikilinks")}
        </label>
        <label>
          {t("filesAndLinks.attachmentFolder")}
          <input
            value={settings.attachmentFolder}
            placeholder="/"
            onChange={(event) => edit({ attachmentFolder: event.target.value })}
          />
        </label>
        <label>
          {t("filesAndLinks.excluded")}
          <textarea
            rows={3}
            value={excluded}
            onChange={(event) => setExcluded(event.target.value)}
          />
        </label>
        <label>
          {t("filesAndLinks.trash")}
          <select
            value={settings.trash}
            onChange={(event) => edit({ trash: event.target.value })}
          >
            <option value="system">{t("filesAndLinks.trashSystem")}</option>
            <option value="local">{t("filesAndLinks.trashLocal")}</option>
            <option value="none">{t("filesAndLinks.trashNone")}</option>
          </select>
        </label>
        <div className={dialogStyles.actions}>
          <button type="button" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button type="submit" className={dialogStyles.primary}>
            {t("settings.save")}
          </button>
        </div>
      </form>
    </div>
  );
}

function savedSettings(): FilesAndLinksView {
  const {
    newFileLocation,
    newFileFolder,
    linkFormat,
    markdownLinks,
    attachmentFolder,
    excluded,
    trash,
  } = useFilesAndLinks.getState();
  return {
    newFileLocation,
    newFileFolder,
    linkFormat,
    markdownLinks,
    attachmentFolder,
    excluded,
    trash,
  };
}
