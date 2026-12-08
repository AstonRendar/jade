Feature: File recovery
  Jade keeps local snapshots of the notes it saves, outside the vault, to browse and restore them.

  Scenario: A note is snapshotted at most every five minutes, only when it changed
    Given an empty vault
    When "ideas.md" is saved as "uno" at minute 0
    And "ideas.md" is saved as "dos" at minute 2
    And "ideas.md" is saved as "tres" at minute 6
    And "ideas.md" is saved as "tres" at minute 12
    And "notas/plan.md" is saved as "plan" at minute 7
    Then the snapshots are:
      | path          | minute |
      | ideas.md      | 6      |
      | ideas.md      | 0      |
      | notas/plan.md | 7      |
    And the snapshot of "ideas.md" at minute 0 contains "uno"

  Scenario: Snapshots older than seven days are deleted
    Given an empty vault
    When "ideas.md" is saved as "uno" at minute 0
    And "ideas.md" is saved as "dos" at minute 20000
    Then the snapshots are:
      | path     | minute |
      | ideas.md | 20000  |
