Feature: Editor settings
  Spellcheck, Vim key bindings and live preview are Obsidian's `spellcheck`, `vimMode` and
  `livePreview` app settings.

  Background:
    Given an empty vault

  Scenario: Spellcheck is on and Vim keys are off until the settings say otherwise
    Then spellcheck is "on" and Vim keys are "off"
    And live preview is "on"

  Scenario: Source mode turns live preview off
    When the editor setting "livePreview" is turned "off"
    Then live preview is "off"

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
