Feature: Properties display
  The way properties are shown in a note is Obsidian's `propertiesInDocument` setting.

  Background:
    Given an empty vault

  Scenario: Properties are visible until the setting says otherwise
    Then the properties display is "visible"

  Scenario: Changing the display keeps the other app settings
    Given the file ".obsidian/app.json" contains:
      """
      {"attachmentFolderPath": "./"}
      """
    When the properties display is set to "source"
    Then the properties display is "source"
    And the file ".obsidian/app.json" reads:
      """
      {
        "attachmentFolderPath": "./",
        "propertiesInDocument": "source"
      }
      """
