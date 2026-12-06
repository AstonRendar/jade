Feature: Bookmarks
  Background:
    Given an empty vault

  Scenario: Bookmarks are kept in Obsidian's bookmarks file
    Given the file ".obsidian/bookmarks.json" contains:
      """
      {"items": [{"type": "graph", "ctime": 1, "title": "Map"}]}
      """
    When the note "ideas.md" is bookmarked at the heading "#Plan"
    And a bookmark group "Reading" is added
    And the search "tag:#todo" is bookmarked
    And the bookmark 4 is moved into the group 3
    Then the bookmarks are "graph Map, file ideas.md#Plan, group Reading [search tag:#todo]"
    When the bookmark 1 is removed
    Then the bookmarks are "file ideas.md#Plan, group Reading [search tag:#todo]"
