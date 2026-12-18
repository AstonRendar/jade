Feature: Appearance settings
  Font size, accent colour, fonts and the CSS snippets that are turned on are Obsidian's
  appearance settings; the snippets are the CSS files of ".obsidian/snippets".

  Background:
    Given an empty vault

  Scenario: Snippets are listed and the chosen appearance is written for Obsidian
    Given the file ".obsidian/snippets/wide.css" contains:
      """
      .markdown-preview-view { max-width: none; }
      """
    And the file ".obsidian/appearance.json" contains:
      """
      {"theme": "obsidian"}
      """
    When the font size is set to 18 with the accent "#2f8f6a" and the snippet "wide"
    Then the appearance has font size 18 and the snippets "wide" of "wide"
    And the snippet "wide" reads ".markdown-preview-view { max-width: none; }"
    And the file ".obsidian/appearance.json" reads:
      """
      {
        "theme": "obsidian",
        "baseFontSize": 18,
        "accentColor": "#2f8f6a",
        "textFontFamily": "",
        "monospaceFontFamily": "",
        "interfaceFontFamily": "",
        "enabledCssSnippets": [
          "wide"
        ]
      }
      """
