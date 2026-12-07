import { describe, expect, it } from "vitest";
import {
  bodyOf,
  blocksOf,
  countWords,
  embeddedPart,
  footnotesOf,
  headingsOf,
  linkTargetsOf,
  moveSection,
  subpathLine,
  withBlockId,
} from "./outline";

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

  it("moves a section with its subsections before another heading", () => {
    // Arrange
    const content = [
      "---",
      "tipo: viaje",
      "---",
      "# Viaje",
      "## Día 1",
      "Llegada.",
      "### Cena",
      "Pasta.",
      "## Día 2",
      "Excursión.",
    ].join("\n");

    // Act
    const moved = moveSection(content, 3, 1, "before");

    // Assert
    expect(moved).toBe(
      [
        "---",
        "tipo: viaje",
        "---",
        "# Viaje",
        "## Día 2",
        "Excursión.",
        "## Día 1",
        "Llegada.",
        "### Cena",
        "Pasta.",
      ].join("\n"),
    );
  });

  it("moves a section after the whole section of another heading", () => {
    // Arrange
    const content = "## A\na\n## B\nb\n### B1\nb1\n";

    // Act
    const moved = moveSection(content, 0, 1, "after");

    // Assert
    expect(moved).toBe("## B\nb\n### B1\nb1\n## A\na\n");
  });

  it("does not move a section into itself", () => {
    // Arrange
    const content = "## A\n### A1\n## B\n";

    // Act
    const moved = moveSection(content, 0, 1, "after");

    // Assert
    expect(moved).toBe(content);
  });

  it("lists footnote definitions and inline footnotes, skipping code", () => {
    // Arrange
    const body = [
      "Roma[^1] y Ostia[^nota].^[Escrito en tren]",
      "```",
      "[^x]: código",
      "```",
      "[^1]: Fundada en 753 a. C.",
      "[^nota]: Puerto de Roma.",
    ].join("\n");

    // Act
    const footnotes = footnotesOf(body);

    // Assert
    expect(footnotes).toEqual([
      { label: "1", text: "Fundada en 753 a. C.", line: 5 },
      { label: "nota", text: "Puerto de Roma.", line: 6 },
      { label: null, text: "Escrito en tren", line: 1 },
    ]);
  });

  it("cuts the embedded heading section or block out of a note", () => {
    // Arrange
    const body = [
      "# Roma",
      "Intro.",
      "## Historia",
      "Fundada en 753.",
      "### Imperio",
      "Augusto.",
      "## Hoy",
      "Capital de Italia. ^capital",
      "",
      "- Coliseo ^coliseo",
      "- Foro",
      "",
      "| a | b |",
      "| - | - |",
      "",
      "^tabla",
    ].join("\n");

    // Act
    const parts = [
      "Historia",
      "historia",
      "^capital",
      "^coliseo",
      "^tabla",
      "Nada",
      undefined,
    ].map((subpath) => embeddedPart(body, subpath));

    // Assert
    expect(parts).toEqual([
      "## Historia\nFundada en 753.\n### Imperio\nAugusto.",
      "## Historia\nFundada en 753.\n### Imperio\nAugusto.",
      "Capital de Italia.",
      "- Coliseo",
      "| a | b |\n| - | - |",
      null,
      body,
    ]);
  });

  it("finds the line of a heading or block and lists block ids", () => {
    // Arrange
    const body = "# Roma\nIntro ^intro\n## Hoy\n- Foro ^foro";

    // Act
    const found = ["hoy", "^foro", "^nada", "Nada"].map((subpath) =>
      subpathLine(body, subpath),
    );

    // Assert
    expect(found).toEqual([
      { line: 3, heading: 1 },
      { line: 4, heading: -1 },
      null,
      null,
    ]);
    expect(
      blocksOf(body)
        .map((block) => block.id)
        .filter((id) => id !== null),
    ).toEqual(["intro", "foro"]);
  });

  it("lists paragraphs and list items as blocks, skipping headings and code", () => {
    // Arrange
    const body =
      "# Plan\n\nFirst idea\nstill first\n\n- item one\n- item two ^two\n\n```\ncode\n```\n";

    // Act
    const blocks = blocksOf(body);

    // Assert
    expect(blocks).toEqual([
      { line: 3, text: "First idea still first", id: null },
      { line: 5, text: "item one", id: null },
      { line: 6, text: "item two", id: "two" },
    ]);
  });

  it("appends a block id to the last line of a block after the frontmatter", () => {
    // Arrange
    const content = "---\ntags: [a]\n---\nFirst idea\nstill first\n";

    // Act
    const linked = withBlockId(content, 1, "abc123");

    // Assert
    expect(linked).toBe(
      "---\ntags: [a]\n---\nFirst idea\nstill first ^abc123\n",
    );
  });
});
