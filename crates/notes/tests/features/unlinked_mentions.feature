Feature: Unlinked mentions
  Notes that name another note without linking to it can be linked from its backlinks.

  Background:
    Given an empty vault
    And the note "Viaje a Roma.md" contains "# Viaje a Roma"

  Scenario: Mentions of the title outside links and code are listed
    Given the note "diario.md" contains "---\ntema: viaje a roma\n---\nPlaneando el viaje a Roma.\nVer [[Viaje a Roma]] y `Viaje a Roma`.\n```\nViaje a Roma\n```\nOtro Viaje a Romano.\n"
    When the unlinked mentions of "Viaje a Roma.md" are requested
    Then the unlinked mentions are:
      | source    | line | text                       |
      | diario.md | 4    | Planeando el viaje a Roma. |

  Scenario: Linking a mention keeps the text as the alias when it differs from the title
    Given the note "diario.md" contains "Planeando el viaje a Roma. Viaje a Roma otra vez.\n"
    When the unlinked mentions of "Viaje a Roma.md" are requested
    And the unlinked mention 1 is linked
    Then the file "diario.md" reads:
      """
      Planeando el [[Viaje a Roma|viaje a Roma]]. Viaje a Roma otra vez.
      """
    When the unlinked mentions of "Viaje a Roma.md" are requested
    And the unlinked mention 1 is linked
    Then the file "diario.md" reads:
      """
      Planeando el [[Viaje a Roma|viaje a Roma]]. [[Viaje a Roma]] otra vez.
      """

  Scenario: A mention that is no longer there is not linked
    Given the note "diario.md" contains "Viaje a Roma\n"
    When the unlinked mentions of "Viaje a Roma.md" are requested
    And "diario.md" is saved with "Hoy no hay viaje a Roma"
    And the unlinked mention 1 is linked
    Then the mention was not linked
    And the file "diario.md" reads:
      """
      Hoy no hay viaje a Roma
      """

  Scenario: The open note lists the other notes it mentions without linking them
    Given the note "Lugares/Roma.md" contains ""
    And the note "Otros/Roma.md" contains ""
    And the note "diario.md" contains ""
    When the outgoing mentions of "diario.md" with the text "Roma y el viaje a Roma; [[Roma]] y diario." are requested
    Then the outgoing mentions are:
      | target          | text         | link                           |
      | Lugares/Roma.md | Roma         | [[Roma]]                       |
      | Viaje a Roma.md | viaje a Roma | [[Viaje a Roma\|viaje a Roma]] |
