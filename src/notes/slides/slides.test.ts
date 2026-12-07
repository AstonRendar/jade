import { describe, expect, it } from "vitest";
import { slidesOf } from "./slides";

describe("slides", () => {
  it("splits the body at horizontal rules outside code blocks", () => {
    // Arrange
    const body =
      "# One\n\nIntro\n\n---\n\n# Two\n\n```\n---\n```\n---\n\n---\nThree\n";

    // Act
    const slides = slidesOf(body);

    // Assert
    expect(slides).toEqual([
      "# One\n\nIntro",
      "# Two\n\n```\n---\n```",
      "Three",
    ]);
  });
});
