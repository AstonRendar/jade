Feature: Edit the views of a base
  Background:
    Given an empty vault
    And the note "Characters/Ana.md" contains "---\ntipo: personaje\n---\n"
    And the note "Characters/Bruno.md" contains "---\ntipo: personaje\n---\n"
    And the note "Places/Tower.md" contains "---\ntipo: lugar\n---\n"
    And the file "Index.base" contains:
      """
      views:
        - type: table
          name: All
          order:
            - file.name
          columnSize:
            file.name: 240
      """

  Scenario: A view is configured from the editor and keeps its other settings
    When the view 1 of the base "Index.base" is configured as:
      | type    | table                 |
      | name    | People                |
      | order   | file.basename, tipo   |
      | sort    | file.basename DESC    |
      | filters | tipo == "personaje"   |
    And the base "Index.base" is queried
    Then the base rows are:
      | path                | cells                |
      | Characters/Bruno.md | Bruno \| personaje   |
      | Characters/Ana.md   | Ana \| personaje     |
    And the file "Index.base" reads:
      """
      views:
        - type: table
          name: People
          order:
            - file.basename
            - tipo
          columnSize:
            file.name: 240
          filters:
            and:
              - tipo == "personaje"
          sort:
            - property: file.basename
              direction: DESC
      """

  Scenario: Views are duplicated and deleted
    When the view 1 of the base "Index.base" is duplicated
    And the view 1 of the base "Index.base" is deleted
    Then the base "Index.base" has 1 view
