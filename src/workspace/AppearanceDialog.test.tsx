import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useAppearance } from "../notes/store/appearanceStore";
import { createI18n } from "../shared/i18n";
import { resetStores } from "../shared/testing/resetStores";
import { AppearanceDialog } from "./AppearanceDialog";

describe("AppearanceDialog", () => {
  let saved: unknown[];

  beforeEach(() => {
    resetStores();
    saved = [];
    mockIPC((command, args) => {
      const values = (args ?? {}) as Record<string, unknown>;
      if (command === "notes_set_appearance") {
        saved.push(values.appearance);
      }
      if (command === "notes_read_snippet") {
        return `/* ${values.name as string} */`;
      }
      return null;
    });
  });

  afterEach(() => {
    clearMocks();
  });

  async function renderDialog(onClose = vi.fn()) {
    const i18n = await createI18n("en");
    render(
      <I18nextProvider i18n={i18n}>
        <AppearanceDialog onClose={onClose} />
      </I18nextProvider>,
    );
  }

  it("explains where snippets go when the vault has none", async () => {
    // Act
    await renderDialog();

    // Assert
    expect(screen.getByText(/\.obsidian\/snippets/)).toBeInTheDocument();
    expect(screen.queryByLabelText("Accent colour")).not.toBeInTheDocument();
  });

  it("saves the font size, accent, fonts and snippets and loads the snippets' CSS", async () => {
    // Arrange
    useAppearance.setState({ snippets: ["dark", "wide"] });
    const onClose = vi.fn();
    await renderDialog(onClose);

    // Act
    fireEvent.change(screen.getByLabelText("Font size: 16 px"), {
      target: { value: "20" },
    });
    await userEvent.click(screen.getByLabelText("Custom accent colour"));
    fireEvent.input(screen.getByLabelText("Accent colour"), {
      target: { value: "#7f6df2" },
    });
    await userEvent.type(screen.getByLabelText("Text font"), "Georgia");
    await userEvent.click(screen.getByLabelText("wide"));
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    // Assert
    expect(onClose).toHaveBeenCalled();
    await waitFor(() =>
      expect(saved).toEqual([
        {
          fontSize: 20,
          accentColor: "#7f6df2",
          textFont: "Georgia",
          monospaceFont: "",
          interfaceFont: "",
          enabledSnippets: ["wide"],
          snippets: ["dark", "wide"],
        },
      ]),
    );
    await waitFor(() =>
      expect(useAppearance.getState().snippetCss).toBe("/* wide */"),
    );
  });
});
