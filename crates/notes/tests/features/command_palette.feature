Feature: Command palette
  Pinned commands live in Obsidian's `.obsidian/command-palette.json`, so they follow the vault.

  Background:
    Given an empty vault

  Scenario: No command is pinned until the settings say so
    Then the pinned commands are ""

  Scenario: Pinning commands keeps the other palette settings
    Given the file ".obsidian/command-palette.json" contains:
      """
      {"pinned": ["switcher:open"], "sort": "recent"}
      """
    When the commands "switcher:open, app:open-settings" are pinned
    Then the pinned commands are "switcher:open, app:open-settings"
    And the file ".obsidian/command-palette.json" reads:
      """
      {
        "pinned": [
          "switcher:open",
          "app:open-settings"
        ],
        "sort": "recent"
      }
      """
