Feature: Daily and unique notes
  Background:
    Given an empty vault

  Scenario: Today's note is created with Obsidian's settings and template
    Given the file ".obsidian/daily-notes.json" contains:
      """
      {"folder": "Diario/", "format": "YYYY/MM/YYYY-MM-DD dddd", "template": "Plantillas/Día"}
      """
    And the note "Plantillas/Día.md" contains "# {{title}}\nEmpezado a las {{time}}\n"
    When the daily note of "2026-12-06" at 09:05 is opened
    Then the daily note is "Diario/2026/12/2026-12-06 Sunday.md" and it was created
    And the file "Diario/2026/12/2026-12-06 Sunday.md" reads:
      """
      # 2026-12-06 Sunday
      Empezado a las 09:05
      """
    When the daily note of "2026-12-06" at 18:00 is opened
    Then the daily note is "Diario/2026/12/2026-12-06 Sunday.md" and it already existed

  Scenario: Without settings the daily note is an empty note named after the date
    When the daily note of "2026-02-01" at 08:00 is opened
    Then the daily note is "2026-02-01.md" and it was created

  Scenario: A unique note is named after the time with Obsidian's unique note creator settings
    Given the file ".obsidian/zk-prefixer.json" contains:
      """
      {"folder": "Zettel", "format": "YYYYMMDDHHmm", "template": "Plantillas/Zettel"}
      """
    And the note "Plantillas/Zettel.md" contains "# {{title}}\n"
    When the unique note of "2026-12-07" at 20:41 is created
    Then the unique note is "Zettel/202612072041.md" and it was created
    And the file "Zettel/202612072041.md" reads:
      """
      # 202612072041
      """

  Scenario: Without settings the unique note is named after the minute in the vault root
    When the unique note of "2026-12-07" at 08:03 is created
    Then the unique note is "202612070803.md" and it was created
