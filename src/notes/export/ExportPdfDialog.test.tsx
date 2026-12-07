import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { ExportPdfDialog } from "./ExportPdfDialog";

describe("export to PDF", () => {
  let printed: number;

  beforeEach(() => {
    resetStores();
    printed = 0;
    mockIPC((command) => {
      if (command === "app_print") {
        printed += 1;
      }
      return null;
    });
  });

  afterEach(() => {
    cleanup();
    clearMocks();
  });

  async function renderDialog(onClose = () => {}) {
    const i18n = await createI18n("en");
    render(
      <I18nextProvider i18n={i18n}>
        <ExportPdfDialog
          path="Viajes/Roma.md"
          source={"Intro **bold**\n"}
          onClose={onClose}
        />
      </I18nextProvider>,
    );
  }

  it("prints the note with its title and the chosen page layout", async () => {
    // Arrange
    await renderDialog();

    // Act
    await userEvent.selectOptions(screen.getByLabelText("Page size"), "Letter");
    await userEvent.selectOptions(
      screen.getByLabelText("Orientation"),
      "landscape",
    );
    await userEvent.selectOptions(screen.getByLabelText("Margins"), "none");
    await userEvent.click(screen.getByRole("button", { name: "Export" }));

    // Assert
    await waitFor(() => expect(printed).toBe(1));
    const page = document.querySelector("[data-print-root]");
    expect(page?.querySelector("h1")?.textContent).toBe("Roma");
    expect(page?.querySelector("strong")?.textContent).toBe("bold");
    expect(page?.querySelector("style")?.textContent).toBe(
      "@page { size: letter landscape; margin: 0; }",
    );
  });

  it("leaves the title out when asked and closes on cancel", async () => {
    // Arrange
    const onClose = vi.fn();
    await renderDialog(onClose);

    // Act
    await userEvent.click(
      screen.getByLabelText("Include the note name as title"),
    );
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));

    // Assert
    expect(document.querySelector("[data-print-root] h1")).toBeNull();
    expect(onClose).toHaveBeenCalled();
  });
});
