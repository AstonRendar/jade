import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { useAppearance } from "../notes/store/appearanceStore";
import type { AppearanceView } from "../shared/bindings/AppearanceView";
import dialogStyles from "../shared/ui/Dialog.module.css";
import { reportingErrors } from "../shared/ui/notificationStore";
import styles from "./SettingsDialog.module.css";

const DEFAULT_ACCENT = "#2f8f6a";

export function AppearanceDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const [appearance, setAppearance] = useState<AppearanceView>(savedAppearance);

  const edit = (changes: Partial<AppearanceView>) =>
    setAppearance((current) => ({ ...current, ...changes }));

  const toggleSnippet = (name: string, enabled: boolean) =>
    edit({
      enabledSnippets: enabled
        ? [...appearance.enabledSnippets, name]
        : appearance.enabledSnippets.filter((snippet) => snippet !== name),
    });

  const save = (event: FormEvent) => {
    event.preventDefault();
    onClose();
    void reportingErrors(() => useAppearance.getState().change(appearance));
  };

  return (
    <div className={dialogStyles.backdrop} onClick={onClose}>
      <form
        role="dialog"
        aria-modal="true"
        aria-label={t("appearance.title")}
        className={`${dialogStyles.dialog} ${styles.settings}`}
        onClick={(event) => event.stopPropagation()}
        onKeyDown={(event) => event.key === "Escape" && onClose()}
        onSubmit={save}
      >
        <h2>{t("appearance.title")}</h2>
        <label>
          {t("appearance.fontSize", { size: appearance.fontSize })}
          <input
            type="range"
            min={10}
            max={30}
            value={appearance.fontSize}
            onChange={(event) => edit({ fontSize: Number(event.target.value) })}
          />
        </label>
        <label className={styles.check}>
          <input
            type="checkbox"
            checked={appearance.accentColor !== ""}
            onChange={(event) =>
              edit({ accentColor: event.target.checked ? DEFAULT_ACCENT : "" })
            }
          />
          {t("appearance.customAccent")}
        </label>
        {appearance.accentColor !== "" && (
          <label>
            {t("appearance.accent")}
            <input
              type="color"
              value={appearance.accentColor}
              onChange={(event) => edit({ accentColor: event.target.value })}
            />
          </label>
        )}
        <label>
          {t("appearance.textFont")}
          <input
            value={appearance.textFont}
            placeholder={t("appearance.defaultFont")}
            onChange={(event) => edit({ textFont: event.target.value })}
          />
        </label>
        <label>
          {t("appearance.interfaceFont")}
          <input
            value={appearance.interfaceFont}
            placeholder={t("appearance.defaultFont")}
            onChange={(event) => edit({ interfaceFont: event.target.value })}
          />
        </label>
        <label>
          {t("appearance.monospaceFont")}
          <input
            value={appearance.monospaceFont}
            placeholder={t("appearance.defaultFont")}
            onChange={(event) => edit({ monospaceFont: event.target.value })}
          />
        </label>
        <fieldset className={styles.group}>
          <legend>{t("appearance.snippets")}</legend>
          {appearance.snippets.length === 0 ? (
            <p className={styles.hint}>{t("appearance.noSnippets")}</p>
          ) : (
            appearance.snippets.map((name) => (
              <label key={name} className={styles.check}>
                <input
                  type="checkbox"
                  checked={appearance.enabledSnippets.includes(name)}
                  onChange={(event) =>
                    toggleSnippet(name, event.target.checked)
                  }
                />
                {name}
              </label>
            ))
          )}
        </fieldset>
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

function savedAppearance(): AppearanceView {
  const {
    fontSize,
    accentColor,
    textFont,
    monospaceFont,
    interfaceFont,
    enabledSnippets,
    snippets,
  } = useAppearance.getState();
  return {
    fontSize,
    accentColor,
    textFont,
    monospaceFont,
    interfaceFont,
    enabledSnippets,
    snippets,
  };
}
