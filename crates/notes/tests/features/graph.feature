Feature: Graph
  The notes of the vault and the links between them form a graph.

  Scenario: Notes are nodes and their links are edges, including unresolved targets
    Given an empty vault
    And the note "a.md" contains "[[b]] y [[b#Intro]], [[Falta]], ![[foto.png]], [[a]] y [[#Arriba]]\n"
    And the note "sub/b.md" contains "Vuelta a [[a]].\n"
    And the note "c.md" contains "Sola.\n"
    When the graph is built
    Then the graph nodes are:
      | id       | resolved |
      | a.md     | yes      |
      | c.md     | yes      |
      | sub/b.md | yes      |
      | Falta    | no       |
    And the graph links are:
      | source   | target   |
      | a.md     | sub/b.md |
      | a.md     | Falta    |
      | sub/b.md | a.md     |
