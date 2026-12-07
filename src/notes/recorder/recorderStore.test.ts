import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resetStores } from "../../shared/testing/resetStores";
import { useAttachmentQueue } from "../store/attachmentQueueStore";
import { useRecorder } from "./recorderStore";

class FakeRecorder {
  static last: FakeRecorder;
  mimeType = "audio/mp4";
  ondataavailable: ((event: { data: Blob }) => void) | null = null;
  onstop: (() => void) | null = null;
  constructor(readonly stream: { getTracks: () => { stop: () => void }[] }) {
    FakeRecorder.last = this;
  }
  start() {}
  stop() {
    this.ondataavailable?.({ data: new Blob(["sound"]) });
    this.onstop?.();
  }
}

describe("recorder", () => {
  const stopTrack = vi.fn();

  beforeEach(() => {
    resetStores();
    vi.stubGlobal("MediaRecorder", FakeRecorder);
    Object.defineProperty(navigator, "mediaDevices", {
      configurable: true,
      value: {
        getUserMedia: vi.fn(async () => ({
          getTracks: () => [{ stop: stopTrack }],
        })),
      },
    });
  });

  afterEach(() => vi.unstubAllGlobals());

  it("queues the recording as an attachment when it stops", async () => {
    // Arrange
    await useRecorder.getState().toggle();
    const recording = useRecorder.getState().recording;

    // Act
    await useRecorder.getState().toggle();

    // Assert
    expect(recording).toBe(true);
    expect(useRecorder.getState().recording).toBe(false);
    expect(stopTrack).toHaveBeenCalled();
    const [file] = useAttachmentQueue.getState().take();
    expect(file?.name).toMatch(/^Recording \d{14}\.m4a$/);
    expect(file?.type).toBe("audio/mp4");
  });
});
