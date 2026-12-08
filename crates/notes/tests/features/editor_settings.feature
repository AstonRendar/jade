Feature: Editor settings
  Spellcheck and Vim key bindings are Obsidian's `spellcheck` and `vimMode` app settings.

  Background:
    Given an empty vault

  Scenario: Spellcheck is on and Vim keys are off until the settings say otherwise
    Then spellcheck is "on" and Vim keys are "off"

  Scenario: Changing a setting keeps the other app settings
    Given the file ".obsidian/app.json" contains:
      """
      {"attachmentFolderPath": "./"}
      """
    When the editor setting "vimMode" is turned "on"
    And the editor setting "spellcheck" is turned "off"
    Then spellcheck is "off" and Vim keys are "on"
    And the file ".obsidian/app.json" reads:
      """
      {
        "attachmentFolderPath": "./",
        "vimMode": true,
        "spellcheck": false
      }
      """
