Feature: Files and links settings
  Where new notes and attachments go, how links are written, which files are excluded and
  where deleted files go are Obsidian's "Files and links" app settings.

  Background:
    Given an empty vault

  Scenario: Obsidian's defaults apply until the settings say otherwise
    Then new notes go to "root", links are "shortest" and deleted files go to "system"

  Scenario: Changing the settings keeps the other app settings
    Given the file ".obsidian/app.json" contains:
      """
      {"vimMode": true}
      """
    When new notes are set to go to the folder "Inbox", links to "relative" and deleted files to "local"
    Then new notes go to "folder", links are "relative" and deleted files go to "local"
    And the file ".obsidian/app.json" reads:
      """
      {
        "vimMode": true,
        "newFileLocation": "folder",
        "newFileFolderPath": "Inbox",
        "newLinkFormat": "relative",
        "useMarkdownLinks": false,
        "attachmentFolderPath": "/",
        "userIgnoreFilters": [],
        "trashOption": "local"
      }
      """

  Scenario: New notes and missing links go to the folder the settings name
    Given the file ".obsidian/app.json" contains:
      """
      {"newFileLocation": "folder", "newFileFolderPath": "Inbox"}
      """
    When a note titled "Ideas" is created
    And the link "Someday" is followed from "Lore/Torre.md"
    Then the vault lists the note "Inbox/Ideas.md"
    And the followed note is "Inbox/Someday.md"

  Scenario: A link with a folder is created where it points
    Given the file ".obsidian/app.json" contains:
      """
      {"newFileLocation": "current"}
      """
    When the link "Archive/Old" is followed from "Lore/Torre.md"
    Then the followed note is "Archive/Old.md"

  Scenario: Excluded files are hidden from search, the graph and unlinked mentions
    Given the file ".obsidian/app.json" contains:
      """
      {"userIgnoreFilters": ["Archive/", "/borrador/"]}
      """
    And the note "Roma.md" contains "Ciudad eterna"
    And the note "diario.md" contains "Hoy en Roma."
    And the note "Archive/viejo.md" contains "Roma otra vez. [[Roma]]"
    And the note "borrador de Roma.md" contains "Roma"
    When the vault is searched for "Roma"
    Then the search hits are:
      | path      | line | text         |
      | diario.md | 1    | Hoy en Roma. |
      | Roma.md   | 0    | Roma         |
    When the graph is built
    Then the graph nodes are:
      | id        | resolved |
      | Roma.md   | yes      |
      | diario.md | yes      |
    When the unlinked mentions of "Roma.md" are requested
    Then the unlinked mentions are:
      | source    | line | text         |
      | diario.md | 1    | Hoy en Roma. |
