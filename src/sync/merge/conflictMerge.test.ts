import { describe, expect, it } from "vitest";
import { conflictOriginal, diffLines, mergeHunks } from "./conflictMerge";

describe("conflict merge", () => {
  it("recognises conflict copies and the note they belong to", () => {
    // Arrange
    const paths = [
      "Viajes/Roma (conflict 2026-12-07 2130).md",
      "Roma (conflict 2026-12-07 2130 2).md",
      "Roma.md",
      "Roma (borrador).md",
    ];

    // Act
    const originals = paths.map(conflictOriginal);

    // Assert
    expect(originals).toEqual(["Viajes/Roma.md", "Roma.md", null, null]);
  });

  it("groups equal lines and the changes between both versions", () => {
    // Arrange
    const ours = "# Roma\nuno\ndos\ntres\nfin";
    const theirs = "# Roma\nuno\nDOS\ntres\nextra\nfin";

    // Act
    const hunks = diffLines(ours, theirs);

    // Assert
    expect(hunks).toEqual([
      { kind: "same", lines: ["# Roma", "uno"] },
      { kind: "change", ours: ["dos"], theirs: ["DOS"] },
      { kind: "same", lines: ["tres"] },
      { kind: "change", ours: [], theirs: ["extra"] },
      { kind: "same", lines: ["fin"] },
    ]);
  });

  it("merges keeping, taking or joining each change", () => {
    // Arrange
    const hunks = diffLines("a\nb\nc\nd", "a\nB\nc\nD");

    // Act
    const merged = mergeHunks(hunks, ["theirs", "both"]);

    // Assert
    expect(merged).toBe("a\nB\nc\nd\nD");
  });
});
