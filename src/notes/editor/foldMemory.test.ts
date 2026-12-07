import { beforeEach, describe, expect, it } from "vitest";
import { readFolds, writeFolds } from "./foldMemory";

describe("fold memory", () => {
  beforeEach(() => localStorage.clear());

  it("keeps the folded lines of each note of each vault apart", () => {
    // Arrange
    writeFolds("/vaults/work", "a.md", [1, 4]);
    writeFolds("/vaults/home", "a.md", [2]);

    // Act
    const work = readFolds("/vaults/work", "a.md");
    const home = readFolds("/vaults/home", "a.md");
    const other = readFolds("/vaults/work", "b.md");

    // Assert
    expect(work).toEqual([1, 4]);
    expect(home).toEqual([2]);
    expect(other).toEqual([]);
  });

  it("forgets a note with nothing folded and ignores values that are not lines", () => {
    // Arrange
    writeFolds("/vaults/work", "a.md", [1]);
    localStorage.setItem("jade:folds:/vaults/work:b.md", '[2, "x", 1.5]');

    // Act
    writeFolds("/vaults/work", "a.md", []);

    // Assert
    expect(localStorage.length).toBe(1);
    expect(readFolds("/vaults/work", "b.md")).toEqual([2]);
  });
});
