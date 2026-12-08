import { describe, expect, it, vi } from "vitest";
import type { Command } from "./commands";
import {
  commandFor,
  formatHotkey,
  hotkeyOf,
  hotkeysOf,
  parseHotkey,
  sameHotkey,
} from "./hotkeys";

const COMMANDS: Command[] = [
  { id: "switcher:open", label: "", hotkey: "Mod+O", run: vi.fn() },
  { id: "workspace:next-tab", label: "", hotkey: "Ctrl+Tab", run: vi.fn() },
  { id: "random-note", label: "", run: vi.fn() },
];

function key(
  init: Partial<KeyboardEvent> & { key: string; code?: string },
): KeyboardEvent {
  return {
    code: "",
    metaKey: false,
    ctrlKey: false,
    shiftKey: false,
    altKey: false,
    ...init,
  } as KeyboardEvent;
}

describe("hotkeys", () => {
  it("parses and formats hotkeys as Obsidian writes them", () => {
    // Arrange
    const spec = "Mod+Shift+F";

    // Act
    const hotkey = parseHotkey(spec);

    // Assert
    expect(hotkey).toEqual({ modifiers: ["Mod", "Shift"], key: "F" });
    expect(formatHotkey(hotkey)).toBe(spec);
  });

  it("reads a key press with the platform's Mod key and the physical letter", () => {
    // Arrange
    const press = key({ key: "ƒ", code: "KeyF", metaKey: true, altKey: true });

    // Act
    const onMac = hotkeyOf(press, true);
    const elsewhere = hotkeyOf(
      key({ key: "f", code: "KeyF", ctrlKey: true }),
      false,
    );

    // Assert
    expect(onMac).toEqual({ modifiers: ["Mod", "Alt"], key: "F" });
    expect(elsewhere).toEqual({ modifiers: ["Mod"], key: "F" });
    expect(hotkeyOf(key({ key: "Shift", shiftKey: true }))).toBeNull();
  });

  it("treats Ctrl as Mod outside macOS", () => {
    // Arrange
    const ctrlTab = parseHotkey("Ctrl+Tab");

    // Act
    const elsewhere = sameHotkey(ctrlTab, parseHotkey("Mod+Tab"), false);
    const onMac = sameHotkey(ctrlTab, parseHotkey("Mod+Tab"), true);

    // Assert
    expect(elsewhere).toBe(true);
    expect(onMac).toBe(false);
  });

  it("finds the command bound to a hotkey, custom bindings first", () => {
    // Arrange
    const custom = {
      "switcher:open": [],
      "random-note": [parseHotkey("Mod+O")],
    };

    // Act
    const byDefault = commandFor(parseHotkey("Mod+O"), COMMANDS, {}, true);
    const customised = commandFor(parseHotkey("Mod+O"), COMMANDS, custom, true);

    // Assert
    expect(byDefault?.id).toBe("switcher:open");
    expect(customised?.id).toBe("random-note");
    expect(hotkeysOf(COMMANDS[0] as Command, custom)).toEqual([]);
  });
});
