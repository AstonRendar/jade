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

  Scenario: Deleted files go to the vault's trash folder, keeping both copies
    Given the file ".obsidian/app.json" contains:
      """
      {"trashOption": "local"}
      """
    And the note "Lore/Torre.md" contains "primera"
    And the note "Torre.md" contains "segunda"
    When "Lore/Torre.md" is deleted
    And "Torre.md" is deleted
    Then the vault does not list "Lore/Torre.md"
    And the file ".trash/Torre.md" reads:
      """
      primera
      """
    And the file ".trash/Torre 1.md" reads:
      """
      segunda
      """

  Scenario: Without a system trash, deleted files go to the vault's trash folder
    Given the note "Torre.md" contains "texto"
    When "Torre.md" is deleted
    Then the file ".trash/Torre.md" reads:
      """
      texto
      """

  Scenario: Deleted files can be removed for good
    Given the file ".obsidian/app.json" contains:
      """
      {"trashOption": "none"}
      """
    And the note "Torre.md" contains "texto"
    When "Torre.md" is deleted
    Then the vault does not list "Torre.md"
    And the folder ".trash" does not exist

  Scenario: New links are written in the configured format
    Given the file ".obsidian/app.json" contains:
      """
      {"newLinkFormat": "relative", "useMarkdownLinks": true, "attachmentFolderPath": "Recursos"}
      """
    And the note "Lugares/Viaje a Roma.md" contains ""
    And the note "Diario/hoy.md" contains "Pienso en el viaje a Roma.\n"
    When the unlinked mentions of "Lugares/Viaje a Roma.md" are requested
    And the unlinked mention 1 is linked
    And the image "mapa.png" is attached to "Diario/hoy.md"
    Then the file "Diario/hoy.md" reads:
      """
      Pienso en el [viaje a Roma](../Lugares/Viaje%20a%20Roma.md).
      """
    And the attachment was saved as "Recursos/mapa.png" and linked as "![](../Recursos/mapa.png)"
    And a new link from "Diario/hoy.md" to "Lugares/Viaje a Roma.md" is "[Viaje a Roma](../Lugares/Viaje%20a%20Roma.md)"
