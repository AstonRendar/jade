import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import {
  cleanup,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nextProvider } from "react-i18next";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { PropertySummaryView } from "../../shared/bindings/PropertySummaryView";
import { createI18n } from "../../shared/i18n";
import { resetStores } from "../../shared/testing/resetStores";
import { PropertiesView } from "./PropertiesView";

const CATALOG: PropertySummaryView[] = [
  { name: "tags", kind: "tags", count: 3, values: ["saga"] },
  { name: "edad", kind: "number", count: 1, values: [] },
  { name: "tipo", kind: "text", count: 2, values: ["lugar", "personaje"] },
];

describe("PropertiesView", () => {
  let calls: Array<[string, Record<string, unknown>]>;

  beforeEach(() => {
    resetStores();
    calls = [];
    mockIPC((command, args) => {
      calls.push([command, (args ?? {}) as Record<string, unknown>]);
      if (command === "notes_list_properties") {
        return CATALOG;
      }
      if (command === "notes_rename_property") {
        return 2;
      }
      return null;
    });
  });

  afterEach(() => {
    cleanup();
    clearMocks();
  });

  it("lists every property of the vault with its type and usage", async () => {
    // Arrange
    await renderView();

    // Act
    const rows = await screen.findAllByRole("listitem");

    // Assert
    expect(rows.map((row) => row.textContent)).toEqual([
      "⌗tags3",
      "≡tipo2",
      "#edad1",
    ]);
  });

  it("renames a property in the whole vault and changes its type", async () => {
    // Arrange
    await renderView();
    const tipo = (await screen.findAllByRole("listitem"))[1] as HTMLElement;

    // Act
    await userEvent.dblClick(within(tipo).getByText("tipo"));
    const name = screen.getByRole("textbox", { name: "Property name" });
    await userEvent.clear(name);
    await userEvent.type(name, "clase{Enter}");
    await userEvent.click(
      screen.getByRole("button", { name: "Type of edad: Number" }),
    );
    await userEvent.click(screen.getByRole("menuitemradio", { name: "Text" }));

    // Assert
    await waitFor(() =>
      expect(
        calls.filter(([command]) => command !== "notes_list_properties"),
      ).toEqual([
        ["notes_rename_property", { from: "tipo", to: "clase" }],
        ["notes_set_property_type", { name: "edad", kind: "text" }],
      ]),
    );
    expect(
      calls.filter(([command]) => command === "notes_list_properties").length,
    ).toBe(3);
  });

  async function renderView() {
    const i18n = await createI18n("en");
    render(
      <I18nextProvider i18n={i18n}>
        <PropertiesView />
      </I18nextProvider>,
    );
  }
});
