import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useHotkeys } from "../notes/store/hotkeyStore";
import type { HotkeyView } from "../shared/bindings/HotkeyView";
import dialogStyles from "../shared/ui/Dialog.module.css";
import { hotkeyLabel } from "../shared/ui/hotkeyLabel";
import { reportingErrors } from "../shared/ui/notificationStore";
import { fuzzyMatch } from "../notes/ui/fuzzyMatch";
import type { Command } from "./commands";
import {
  formatHotkey,
  hotkeyOf,
  hotkeysOf,
  sameHotkey,
  type CustomHotkeys,
} from "./hotkeys";
import styles from "./HotkeysDialog.module.css";

type HotkeysDialogProps = { commands: Command[]; onClose: () => void };

export function HotkeysDialog({ commands, onClose }: HotkeysDialogProps) {
  const { t } = useTranslation();
  const custom = useHotkeys((state) => state.custom);
  const [query, setQuery] = useState("");
  const [recording, setRecording] = useState<string | null>(null);
  const dialog = useRef<HTMLDivElement>(null);

  useEffect(() => dialog.current?.focus(), []);

  const named = useMemo(
    () =>
      commands
        .map((command) => ({ command, name: t(command.label) }))
        .filter(({ name }) => query.trim() === "" || fuzzyMatch(query, name))
        .sort((a, b) => a.name.localeCompare(b.name)),
    [commands, query, t],
  );

  const change = (command: string, hotkeys: HotkeyView[] | null) =>
    void reportingErrors(() => useHotkeys.getState().change(command, hotkeys));

  const record = (event: React.KeyboardEvent) => {
    if (recording === null) {
      if (event.key === "Escape") {
        onClose();
      }
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") {
      setRecording(null);
      return;
    }
    const hotkey = hotkeyOf(event.nativeEvent);
    const command = commands.find(({ id }) => id === recording);
    if (hotkey === null || !command) {
      return;
    }
    setRecording(null);
    change(command.id, [...hotkeysOf(command, custom), hotkey]);
  };

  return (
    <div className={dialogStyles.backdrop}>
      <div
        ref={dialog}
        tabIndex={-1}
        role="dialog"
        aria-modal="true"
        aria-label={t("hotkeys.title")}
        className={styles.dialog}
        onKeyDown={record}
      >
        <h2>{t("hotkeys.title")}</h2>
        <input
          type="search"
          aria-label={t("hotkeys.filter")}
          placeholder={t("hotkeys.filter")}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
        <ul className={styles.commands}>
          {named.map(({ command, name }) => {
            const hotkeys = hotkeysOf(command, custom);
            return (
              <li key={command.id}>
                <span className={styles.name}>{name}</span>
                <span className={styles.keys}>
                  {hotkeys.map((hotkey) => {
                    const label = hotkeyLabel(formatHotkey(hotkey));
                    const conflict = isTaken(hotkey, command, commands, custom);
                    return (
                      <span
                        key={formatHotkey(hotkey)}
                        className={styles.key}
                        data-conflict={conflict}
                        title={conflict ? t("hotkeys.conflict") : undefined}
                      >
                        {label}
                        <button
                          type="button"
                          aria-label={t("hotkeys.remove", { hotkey: label })}
                          onClick={() =>
                            change(
                              command.id,
                              hotkeys.filter((other) => other !== hotkey),
                            )
                          }
                        >
                          ×
                        </button>
                      </span>
                    );
                  })}
                  {recording === command.id ? (
                    <span className={styles.recording}>
                      {t("hotkeys.press")}
                    </span>
                  ) : (
                    hotkeys.length === 0 && (
                      <span className={styles.blank}>{t("hotkeys.blank")}</span>
                    )
                  )}
                </span>
                {command.id in custom && (
                  <button
                    type="button"
                    aria-label={t("hotkeys.restore", { command: name })}
                    title={t("hotkeys.restore", { command: name })}
                    onClick={() => change(command.id, null)}
                  >
                    ↺
                  </button>
                )}
                <button
                  type="button"
                  aria-label={t("hotkeys.add", { command: name })}
                  title={t("hotkeys.add", { command: name })}
                  onClick={() => {
                    setRecording(command.id);
                    dialog.current?.focus();
                  }}
                >
                  +
                </button>
              </li>
            );
          })}
        </ul>
        <div className={dialogStyles.actions}>
          <button type="button" onClick={onClose}>
            {t("common.close")}
          </button>
        </div>
      </div>
    </div>
  );
}

function isTaken(
  hotkey: HotkeyView,
  owner: Command,
  commands: Command[],
  custom: CustomHotkeys,
): boolean {
  return commands.some(
    (command) =>
      command.id !== owner.id &&
      hotkeysOf(command, custom).some((other) => sameHotkey(other, hotkey)),
  );
}
