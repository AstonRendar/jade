Feature: Notes and history through the app
  Background:
    Given a folder "notes" with the note "a.md"
    And the app on "laptop" opened the folder "notes"

  Scenario: Organising notes
    When the app on "laptop" creates the note "Ideas" in the root
    And the app on "laptop" creates the folder "projects"
    And the app on "laptop" renames "Ideas.md" to "projects/Ideas.md"
    And the app on "laptop" saves "projects/Ideas.md" with "see [[a]]"
    Then the vault on "laptop" lists "projects/Ideas.md"
    And "projects/Ideas.md" on "laptop" reads "see [[a]]"
    And searching "see" on "laptop" finds "projects/Ideas.md"
    And the backlinks of "a.md" on "laptop" come from "projects/Ideas.md"
    And the link "a" on "laptop" resolves to "a.md"

  Scenario: Opening today's note twice creates it once
    When the app on "laptop" opens the daily note of "2026-12-06"
    Then the daily note "2026-12-06.md" was created
    When the app on "laptop" opens the daily note of "2026-12-06"
    Then the daily note "2026-12-06.md" already existed

  Scenario: Creating a base
    When the app on "laptop" creates the base "Index" in the root
    Then the vault on "laptop" lists "Index.base"

  Scenario: Following a missing link creates the note
    When the app on "laptop" follows the link "Someday"
    Then the vault on "laptop" lists "Someday.md"

  Scenario: Querying a base
    Given the folder "notes" has the file "Index.base" with "views:\n  - order: [file.name, status, file.tags, file.links]"
    And the folder "notes" has the file "Ideas.md" with "---\nstatus: open\ntags: [idea]\n---\nsee [[a]]"
    Then the base "Index.base" on "laptop" shows "Ideas.md" with "Ideas.md | open | idea | a"
    When the app on "laptop" sets the status of "Ideas.md" to "done" from the base
    Then "Ideas.md" on "laptop" reads "---\nstatus: done\ntags:\n  - idea\n---\nsee [[a]]"
    And the app on "laptop" lists the tag "idea" in 1 note

  Scenario: Bases embedded in a note
    Given the folder "notes" has the file "Links.base" with "filters: file.hasLink(this.file)\nviews:\n  - order: [file.name]"
    And the folder "notes" has the file "Ideas.md" with "see [[Plans]]"
    And the folder "notes" has the file "Plans.md" with "![[Links.base]]"
    Then the base "Links.base" embedded in "Plans.md" on "laptop" shows "Ideas.md" with "Ideas.md"
    And the base block "views:\n  - order: [file.name]\n    filters: file.name == this.file.name" in "Plans.md" on "laptop" shows "Plans.md" with "Plans.md"

  Scenario: Choosing how properties are shown
    When the app on "laptop" shows properties as "hidden"
    Then the app on "laptop" shows properties as "hidden" in the vault settings
    When the app on "laptop" shows properties as "sideways"
    Then the app on "laptop" fails with "invalid_settings"

  Scenario: Pinning and running commands from the palette
    When the app on "laptop" pins the commands "switcher:open, app:open-settings"
    And the app on "laptop" runs the command "global-search:open"
    Then the app on "laptop" has the pinned commands "switcher:open, app:open-settings"
    And the app on "laptop" remembers the recent commands "global-search:open"

  Scenario: Configuring a base view from the app
    Given the folder "notes" has the file "Index.base" with "views:\n  - type: table\n    name: All"
    When the app on "laptop" adds the view "Recent" to the base "Index.base"
    Then the base "Index.base" on "laptop" has the views "All, Recent"

  Scenario: Adding a note from a base
    Given the folder "notes" has the file "Index.base" with "filters: activo == true\nviews:\n  - type: table"
    When the app on "laptop" adds the note "Plan" from the base "Index.base" as "Plan.md"
    Then "Plan.md" on "laptop" reads "---\nactivo: true\n---\n"

  Scenario: A malformed base is reported with its code
    Given the folder "notes" has the file "Broken.base" with "views: ["
    When the app on "laptop" queries the base "Broken.base"
    Then the app on "laptop" fails with "invalid_base"

  Scenario: Editing properties as a form
    Given the folder "notes" has the file "Ideas.md" with "---\nstatus: 🌱 open\n---\nbody"
    When the app on "laptop" sets the property "done" of "Ideas.md" to true
    Then "Ideas.md" on "laptop" has the properties "status, done" and the body "body"
    And the vault on "laptop" knows the property "done" as a checkbox
    When the app on "laptop" makes "status" a list
    Then the vault on "laptop" knows the property "status" as a list
    When the app on "laptop" renames the property "done" to "finished"
    Then "Ideas.md" on "laptop" has the properties "status, finished" and the body "body"

  Scenario: Pasting an image into a note
    When the app on "laptop" attaches "Pasted image.png" to "a.md"
    Then the image is linked as "![[Pasted image.png]]" and "Pasted image.png" resolves to "Pasted image.png" on "laptop"

  Scenario: Writing a new link
    Given the app on "laptop" saves "Lugares/Roma.md" with "ciudad"
    Then the app on "laptop" writes a link from "a.md" to "Lugares/Roma.md" as "[[Roma]]"

  Scenario: Bookmarking a note and removing the bookmark
    When the app on "laptop" bookmarks "a.md"
    Then the app on "laptop" lists 1 bookmark to "a.md"
    When the app on "laptop" removes the first bookmark
    Then the app on "laptop" lists 0 bookmark to "a.md"

  Scenario: Inserting a template into a note
    Given the folder "notes" has the file "Templates/Meeting.md" with "## {{title}}\n"
    And the folder "notes" has the file ".obsidian/templates.json" with "{folder: Templates}"
    Then the app on "laptop" lists the template "Templates/Meeting.md"
    When the app on "laptop" inserts "Templates/Meeting.md" at the start of "a.md"
    Then the inserted text reads "## a\n"

  Scenario: Deleting a note
    When the app on "laptop" deletes "a.md"
    Then the vault on "laptop" does not list "a.md"

  Scenario: Versioning a plain folder
    When the app on "laptop" initialises a repository
    And the app on "laptop" synchronizes
    Then the repository on "laptop" has nothing pending
    And the history of "a.md" on "laptop" has 1 revision
    And the first revision of "a.md" on "laptop" reads "text"

  Scenario: Forgetting a recent vault
    When the app on "laptop" forgets the folder "notes"
    Then "laptop" remembers no vaults

  Scenario: Recovering a deleted note from its snapshot
    When the app on "laptop" saves "a.md" with "first draft"
    And the app on "laptop" deletes "a.md"
    Then the snapshot of "a.md" on "laptop" reads "first draft"
