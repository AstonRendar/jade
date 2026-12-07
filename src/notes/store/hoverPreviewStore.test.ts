import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resetStores } from "../../shared/testing/resetStores";
import { HIDE_DELAY_MS, useHoverPreview } from "./hoverPreviewStore";

describe("hover preview", () => {
  beforeEach(() => {
    resetStores();
    vi.useFakeTimers();
  });

  afterEach(() => vi.useRealTimers());

  it("hides a while after leaving unless the popover is entered", () => {
    // Arrange
    const store = useHoverPreview.getState();
    store.show("Plan", 10, 20);

    // Act
    store.leave();
    store.keep();
    vi.advanceTimersByTime(HIDE_DELAY_MS);
    const kept = useHoverPreview.getState().request;
    store.leave();
    vi.advanceTimersByTime(HIDE_DELAY_MS);

    // Assert
    expect(kept).toEqual({ target: "Plan", x: 10, y: 20 });
    expect(useHoverPreview.getState().request).toBeNull();
  });
});
