import { describe, expect, it } from "vitest";
import { pageStyle } from "./pageStyle";

describe("page style", () => {
  it("describes the printed page size, orientation and margins", () => {
    // Arrange
    const options = [
      { size: "A4", orientation: "portrait", margin: "normal" },
      { size: "Letter", orientation: "landscape", margin: "none" },
      { size: "A5", orientation: "portrait", margin: "narrow" },
    ] as const;

    // Act
    const styles = options.map(pageStyle);

    // Assert
    expect(styles).toEqual([
      "@page { size: A4 portrait; margin: 20mm; }",
      "@page { size: letter landscape; margin: 0; }",
      "@page { size: A5 portrait; margin: 10mm; }",
    ]);
  });
});
