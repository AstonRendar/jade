import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { SlidesView } from "./SlidesView";

describe("slides view", () => {
  beforeEach(() => {
    resetStores();
    mockIPC(() => null);
  });

  afterEach(() => {
    cleanup();
    clearMocks();
  });

  it("presents one slide at a time and moves with the keyboard", async () => {
    // Arrange
    const onClose = vi.fn();
    const i18n = await createI18n("en");
    render(
      <I18nextProvider i18n={i18n}>
        <SlidesView
          path="Talk.md"
          source={"# One\n\n---\n\n# Two\n\n---\n\n# Three"}
          onClose={onClose}
        />
      </I18nextProvider>,
    );
    const heading = () => screen.getByRole("heading").textContent;
    const first = heading();

    // Act
    await userEvent.keyboard("{ArrowRight}{ArrowRight}{ArrowRight}");
    const last = heading();
    await userEvent.keyboard("{ArrowLeft}");
    const back = heading();
    await userEvent.keyboard("{Escape}");

    // Assert
    expect([first, last, back]).toEqual(["One", "Three", "Two"]);
    expect(screen.getByText("2 / 3")).toBeInTheDocument();
    expect(onClose).toHaveBeenCalled();
  });
});
