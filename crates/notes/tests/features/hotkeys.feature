Feature: Hotkeys
  Custom hotkeys live in Obsidian's `.obsidian/hotkeys.json`, shared by both apps.

  Background:
    Given an empty vault

  Scenario: Binding, unbinding and restoring commands keeps the other hotkeys
    Given the file ".obsidian/hotkeys.json" contains:
      """
      {"editor:toggle-bold": [{"modifiers": ["Mod"], "key": "B"}]}
      """
    When the command "switcher:open" is bound to "Mod+Shift" "O"
    And the command "app:open-settings" is unbound
    Then the hotkeys are:
      | command            | hotkeys     |
      | app:open-settings  |             |
      | editor:toggle-bold | Mod+B       |
      | switcher:open      | Mod+Shift+O |
    When the command "switcher:open" is restored to its default
    Then the hotkeys are:
      | command            | hotkeys |
      | app:open-settings  |         |
      | editor:toggle-bold | Mod+B   |
