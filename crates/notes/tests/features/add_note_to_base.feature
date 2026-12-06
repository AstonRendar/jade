Feature: Add a note from a base
  Background:
    Given an empty vault
    And the file "Bases/Cast.base" contains:
      """
      filters:
        and:
          - file.hasTag("saga")
      views:
        - type: table
          name: Heroes
          filters: file.inFolder("Characters") && tipo == "héroe"
        - type: table
          name: Anything
      """

  Scenario: The new note meets the filters of the view it is added from
    When the note "Ana" is added from the view "Heroes" of the base "Bases/Cast.base"
    Then the file "Characters/Ana.md" reads:
      """
      ---
      tags:
        - saga
      tipo: héroe
      ---
      """
    And the view "Heroes" of the base "Bases/Cast.base" shows "Characters/Ana.md"

  Scenario: Without a required folder the note goes next to the base
    When the note "Idea" is added from the view "Anything" of the base "Bases/Cast.base"
    Then the view "Anything" of the base "Bases/Cast.base" shows "Bases/Idea.md"
