import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { usePinnedCommands } from "../notes/store/pinnedCommandStore";
import { fuzzyMatch } from "../notes/ui/fuzzyMatch";
import { usePreferences } from "../preferences/store/preferencesStore";
import { useHotkeys } from "../notes/store/hotkeyStore";
import type { HotkeyView } from "../shared/bindings/HotkeyView";
import { hotkeyLabel } from "../shared/ui/hotkeyLabel";
import { formatHotkey, hotkeysOf } from "./hotkeys";
import { reportingErrors } from "../shared/ui/notificationStore";
import { Palette, type PaletteOption } from "../shared/ui/Palette";
import type { Command } from "./commands";

export function CommandPalette({
  commands,
  onClose,
}: {
  commands: Command[];
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const [query, setQuery] = useState("");
  const pinned = usePinnedCommands((state) => state.ids);
  const recent = usePreferences((state) => state.preferences?.recentCommands);
  const custom = useHotkeys((state) => state.custom);
  const options = useMemo(() => {
    const rankOf = (id: string) => {
      const pin = pinned.indexOf(id);
      if (pin >= 0) {
        return pin - 2000;
      }
      const used = recent?.indexOf(id) ?? -1;
      return used >= 0 ? used - 1000 : 0;
    };
    const named = commands.map((command) => ({
      command,
      name: t(command.label),
    }));
    const ranked =
      query.trim() === ""
        ? named
            .map((item) => ({ ...item, rank: rankOf(item.command.id) }))
            .sort((a, b) => a.rank - b.rank || a.name.localeCompare(b.name))
        : named
            .flatMap((item) => {
              const match = fuzzyMatch(query, item.name);
              return match ? [{ ...item, rank: -match.score }] : [];
            })
            .sort((a, b) => a.rank - b.rank);
    return ranked.map(({ command, name }): PaletteOption => ({
      id: command.id,
      label: name,
      shortcut: shortcutOf(hotkeysOf(command, custom)[0]),
      pinned: pinned.includes(command.id),
    }));
  }, [commands, custom, pinned, query, recent, t]);

  return (
    <Palette
      label={t("commands.palette")}
      placeholder={t("commands.placeholder")}
      query={query}
      options={options}
      onQuery={setQuery}
      onPick={(option) => {
        onClose();
        commands.find((command) => command.id === option.id)?.run();
        void reportingErrors(() =>
          usePreferences.getState().rememberCommand(option.id),
        );
      }}
      onClose={onClose}
      pinning={{
        pinLabel: t("commands.pin"),
        unpinLabel: t("commands.unpin"),
        onToggle: (option) =>
          void reportingErrors(() =>
            usePinnedCommands.getState().toggle(option.id),
          ),
      }}
    />
  );
}

function shortcutOf(hotkey: HotkeyView | undefined): string | undefined {
  return hotkey && hotkeyLabel(formatHotkey(hotkey));
}
