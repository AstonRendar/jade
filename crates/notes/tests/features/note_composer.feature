Feature: Note composer
  A note can be merged into another one, keeping its links working.

  Background:
    Given an empty vault

  Scenario: Merging a note appends its body, joins its properties and redirects its links
    Given the note "Ideas/Roma.md" contains "---\ntags:\n  - viaje\n---\nCiudad eterna.\n"
    And the note "Viaje.md" contains "---\ntags:\n  - plan\n---\n# Viaje\nVer [[Roma]].\n"
    And the note "diario.md" contains "Hoy [[Roma]] y [[Ideas/Roma|la ciudad]].\n"
    When "Ideas/Roma.md" is merged into "Viaje.md"
    Then the file "Viaje.md" reads:
      """
      ---
      tags:
        - plan
        - viaje
      ---
      # Viaje
      Ver [[Viaje]].

      Ciudad eterna.
      """
    And the file "diario.md" reads:
      """
      Hoy [[Viaje]] y [[Viaje|la ciudad]].
      """
    And the vault does not list "Ideas/Roma.md"

  Scenario: A note cannot be merged into itself
    Given the note "Viaje.md" contains "# Viaje\n"
    When "Viaje.md" is merged into "Viaje.md"
    Then the operation fails because the move is not possible
