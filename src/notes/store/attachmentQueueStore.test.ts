import { beforeEach, describe, expect, it } from "vitest";
import { resetStores } from "../../shared/testing/resetStores";
import { useAttachmentQueue } from "./attachmentQueueStore";

describe("attachment queue", () => {
  beforeEach(resetStores);

  it("hands the queued files over once", () => {
    // Arrange
    const file = new File(["a"], "Recording.webm");
    useAttachmentQueue.getState().add([file]);

    // Act
    const taken = useAttachmentQueue.getState().take();

    // Assert
    expect(taken).toEqual([file]);
    expect(useAttachmentQueue.getState().take()).toEqual([]);
  });
});
