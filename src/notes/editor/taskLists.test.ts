import { describe, expect, it } from "vitest";
import { flipTask, toggleTask } from "./taskLists";

describe("task lists", () => {
  it("checks and unchecks tasks, also numbered, nested and quoted ones", () => {
    // Arrange
    const lines = [
      "- [ ] Write",
      "  * [x] Publish",
      "1. [X] Plan",
      "> - [ ] Quoted",
    ];

    // Act
    const flipped = lines.map(flipTask);

    // Assert
    expect(flipped).toEqual([
      "- [x] Write",
      "  * [ ] Publish",
      "1. [ ] Plan",
      "> - [x] Quoted",
    ]);
  });

  it("leaves lines that are not tasks alone when flipping", () => {
    // Arrange
    const lines = ["- Write", "[ ] Not a list", "Plain"];

    // Act
    const flipped = lines.map(flipTask);

    // Assert
    expect(flipped).toEqual(lines);
  });

  it("turns list items and plain lines into tasks when toggling", () => {
    // Arrange
    const lines = ["- [ ] Write", "  - Plan", "Plain", "", "  Indented"];

    // Act
    const toggled = lines.map(toggleTask);

    // Assert
    expect(toggled).toEqual([
      "- [x] Write",
      "  - [ ] Plan",
      "- [ ] Plain",
      "- [ ] ",
      "  - [ ] Indented",
    ]);
  });
});
