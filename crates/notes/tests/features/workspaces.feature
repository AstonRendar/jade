Feature: Workspaces
  Layouts of tabs and panes are saved by name in Obsidian's workspaces file.

  Background:
    Given an empty vault

  Scenario: A saved workspace is listed, loaded and deleted, keeping Obsidian's other workspaces
    Given the file ".obsidian/workspaces.json" contains:
      """
      {"workspaces": {"Obsidian": {"main": {"type": "split", "children": [], "direction": "vertical"}, "left": {"collapsed": true}}}, "active": "Obsidian"}
      """
    When the workspace "Writing" is saved with the panes "plan.md, ideas.md > ideas.md | map.png > map.png" side by side
    Then the workspaces are "Obsidian, Writing" with "Writing" active
    When the workspace "Writing" is loaded
    Then the loaded panes are "plan.md, ideas.md > ideas.md | map.png > map.png"
    When the workspace "Obsidian" is loaded
    And the workspace "Writing" is deleted
    Then the workspaces are "Obsidian" with "Obsidian" active
    And the file ".obsidian/workspaces.json" reads:
      """
      {
        "workspaces": {
          "Obsidian": {
            "main": {
              "type": "split",
              "children": [],
              "direction": "vertical"
            },
            "left": {
              "collapsed": true
            }
          }
        },
        "active": "Obsidian"
      }
      """
