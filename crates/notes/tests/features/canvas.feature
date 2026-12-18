Feature: Canvas
  A canvas is a JSON Canvas file (".canvas") of cards — text, notes and other files, web links
  and groups — joined by edges. Jade keeps what it does not know about each card.

  Background:
    Given an empty vault

  Scenario: A new canvas gets a card linked to a note
    When the canvas "Board" is created
    And a text card "Plan the trip" linked to a card of the note "Trips/Rome.md" is saved in "Board.canvas"
    Then the canvas "Board.canvas" has 2 cards and 1 edge

  Scenario: Saving keeps what Jade does not know about a card
    Given the file "Old.canvas" contains:
      """
      {"nodes":[{"id":"a","type":"text","text":"Hi","x":0,"y":0,"width":250,"height":60,"styleAttributes":{"border":"dashed"}}],"edges":[]}
      """
    When a text card "Plan the trip" linked to a card of the note "Trips/Rome.md" is saved in "Old.canvas" as card "a"
    Then the file "Old.canvas" still mentions "dashed"
