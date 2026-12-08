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
