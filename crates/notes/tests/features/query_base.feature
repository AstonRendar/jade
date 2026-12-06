Feature: Query a base
  Background:
    Given an empty vault
    And the note "Characters/Ana.md" contains "---\ntipo: personaje\ntags:\n  - saga\n---\nSee [[Tower]]"
    And the note "Places/Tower.md" contains "---\ntipo: lugar\n---\n#saga"
    And the note "_Workshop/Draft.md" contains "---\ntipo: personaje\n---\n"
    And the file "Index.base" contains:
      """
      filters:
        and:
          - file.ext == "md"
          - '!file.inFolder("_Workshop")'
      properties:
        tipo:
          displayName: Type
      views:
        - type: table
          name: Characters
          filters: tipo == "personaje"
          order:
            - file.name
            - tipo
            - file.tags
        - type: table
          name: Everything
          order:
            - file.basename
            - file.links
          sort:
            - property: file.basename
              direction: DESC
      """

  Scenario: The first view applies the global and view filters
    When the base "Index.base" is queried
    Then the base table has the columns "file.name, Type, file.tags"
    And the base rows are:
      | path              | cells                      |
      | Characters/Ana.md | Ana.md \| personaje \| saga |

  Scenario: Another view is chosen by name and sorted
    When the view "Everything" of the base "Index.base" is queried
    Then the base rows are:
      | path              | cells                     |
      | Places/Tower.md   | Tower \|                  |
      | Characters/Ana.md | Ana \| Tower               |

  Scenario: A malformed base is reported
    Given the file "Broken.base" contains:
      """
      views: [
      """
    When the base "Broken.base" is queried
    Then the operation fails because the base is invalid

  Scenario: Dates are compared with today and shifted by durations
    Given the note "Tasks/Soon.md" contains "---\ndue: 2026-12-08\n---\n"
    And the note "Tasks/Later.md" contains "---\ndue: 2027-03-01\n---\n"
    And the file "Tasks.base" contains:
      """
      filters: file.inFolder("Tasks")
      formulas:
        reminder: (date(due) - "1 day").format("ddd D MMM")
      views:
        - type: table
          filters: date(due) < today() + "1 week"
          order:
            - file.basename
            - formula.reminder
      """
    When the base "Tasks.base" is queried
    Then the base rows are:
      | path          | cells           |
      | Tasks/Soon.md | Soon \| Mon 7 Dec |

  Scenario: A new base lists every file in one table
    When a base named "Everything" is created in "Places"
    And the base "Places/Everything.base" is queried
    Then the base table has the columns "file.name"

  Scenario: A base embedded in a note filters by that note
    Given the file "Linked.base" contains:
      """
      filters: file.hasLink(this.file)
      views:
        - type: table
          order:
            - file.basename
      """
    When the base "Linked.base" embedded in "Places/Tower.md" is queried
    Then the base rows are:
      | path              | cells |
      | Characters/Ana.md | Ana   |

  Scenario: A base written in a code block of a note
    When this base in a code block of "Characters/Ana.md" is queried:
      """
      filters: file.name == this.file.name
      views:
        - type: table
          order:
            - tipo
      """
    Then the base rows are:
      | path              | cells     |
      | Characters/Ana.md | personaje |

  Scenario: Columns are summarised with the base's own formulas
    Given the note "Places/Gate.md" contains "---\ntipo: lugar\naltura: 12\n---\n"
    And the note "Places/Wall.md" contains "---\ntipo: lugar\naltura: 4\n---\n"
    And the file "Heights.base" contains:
      """
      filters: file.inFolder("Places")
      summaries:
        Spread: (values.max() - values.min()) / values.mean()
      views:
        - type: table
          order:
            - file.basename
            - altura
          summaries:
            file.basename: Filled
            altura: Spread
      """
    When the base "Heights.base" is queried
    Then the base summaries are "Filled: 3, Spread: 1"

  Scenario: Regular expressions filter and rewrite text
    Given the file "Initials.base" contains:
      """
      filters: /^(ana|tower)$/i.matches(file.basename)
      formulas:
        initial: file.basename.replace(/^(.).*$/, "$1.")
      views:
        - type: table
          order:
            - file.basename
            - formula.initial
          sort:
            - property: file.basename
              direction: ASC
      """
    When the base "Initials.base" is queried
    Then the base rows are:
      | path              | cells       |
      | Characters/Ana.md | Ana \| A.   |
      | Places/Tower.md   | Tower \| T. |
