import { describe, expect, it } from "vitest";
import { bodyOf, countWords, headingsOf, linkTargetsOf } from "./outline";

describe("outline", () => {
  it("lists the headings of the body with their level and line, skipping code", () => {
    // Arrange
    const body = [
      "# Torre",
      "texto",
      "## Origen ##",
      "```",
      "# no es título",
      "```",
      "### Ruinas  ",
      "#etiqueta",
    ].join("\n");

    // Act
    const headings = headingsOf(body);

    // Assert
    expect(headings).toEqual([
      { level: 1, text: "Torre", line: 1 },
      { level: 2, text: "Origen", line: 3 },
      { level: 3, text: "Ruinas", line: 7 },
    ]);
  });

  it("drops the properties block to get the body", () => {
    // Arrange
    const content = "---\ntipo: torre\n---\n# Torre\n";

    // Act
    const body = bodyOf(content);

    // Assert
    expect(body).toBe("# Torre\n");
    expect(bodyOf("# Sin propiedades")).toBe("# Sin propiedades");
  });

  it("finds each link target once, embeds included, outside code", () => {
    // Arrange
    const body =
      "Ver [[Ana|la maga]] y [[Torre#Origen]], ![[mapa.png]], [[Ana]] `[[código]]`";

    // Act
    const targets = linkTargetsOf(body);

    // Assert
    expect(targets).toEqual(["Ana", "Torre", "mapa.png"]);
  });

  it("counts words and characters", () => {
    // Arrange
    const body = "# Torre\nLa torre  vieja, ¿sigue en pie?";

    // Act
    const count = countWords(body);

    // Assert
    expect(count).toEqual({ words: 7, characters: 39 });
  });
});
