import { describe, expect, it } from "vitest";
import { DEFAULT_APPEARANCE } from "../store/appearanceStore";
import { applyAppearance } from "./applyAppearance";

describe("applyAppearance", () => {
  it("sets the vault's fonts, accent and snippets and undoes them", () => {
    // Arrange
    const style = document.documentElement.style;

    // Act
    const undo = applyAppearance(
      {
        ...DEFAULT_APPEARANCE,
        fontSize: 18,
        accentColor: "#7f6df2",
        textFont: "Georgia",
      },
      ".markdown { color: red; }",
    );
    const applied = {
      size: style.getPropertyValue("--font-text-size"),
      text: style.getPropertyValue("--font-text"),
      monospace: style.getPropertyValue("--font-monospace"),
      accent: style.getPropertyValue("--accent"),
      snippets: document.getElementById("jade-css-snippets")?.textContent,
    };
    undo();

    // Assert
    expect(applied).toEqual({
      size: "18px",
      text: "Georgia, var(--font-interface)",
      monospace: "",
      accent: "#7f6df2",
      snippets: ".markdown { color: red; }",
    });
    expect(style.getPropertyValue("--font-text-size")).toBe("");
    expect(style.getPropertyValue("--accent")).toBe("");
    expect(document.getElementById("jade-css-snippets")).toBeNull();
  });
});
