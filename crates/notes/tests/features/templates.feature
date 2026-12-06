Feature: Templates
  Background:
    Given an empty vault
    And the file ".obsidian/templates.json" contains:
      """
      {"folder": "Plantillas", "dateFormat": "DD/MM/YYYY"}
      """
    And the note "Plantillas/Libro.md" contains "---\ntags: [libro]\n---\nLeído: {{date}} · {{title}}\n"

  Scenario: Inserting a template merges its properties and fills its variables
    Given the note "Ana.md" contains "---\nautor: Tolstói\n---\nNotas\n"
    Then the templates are "Plantillas/Libro.md"
    When the template "Plantillas/Libro.md" is inserted at the end of "Ana.md" on "2026-12-06"
    Then the note with the template reads:
      """
      ---
      autor: Tolstói
      tags:
        - libro
      ---
      Notas
      Leído: 06/12/2026 · Ana
      """
