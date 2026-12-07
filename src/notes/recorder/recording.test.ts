import { describe, expect, it } from "vitest";
import { recordingName } from "./recording";

describe("recording", () => {
  it("names recordings after the moment they were made", () => {
    // Arrange
    const now = new Date(2026, 11, 7, 9, 5, 7);

    // Act
    const names = [
      recordingName("audio/webm;codecs=opus", now),
      recordingName("audio/mp4", now),
      recordingName("audio/ogg", now),
      recordingName("", now),
    ];

    // Assert
    expect(names).toEqual([
      "Recording 20261207090507.webm",
      "Recording 20261207090507.m4a",
      "Recording 20261207090507.ogg",
      "Recording 20261207090507.webm",
    ]);
  });
});
