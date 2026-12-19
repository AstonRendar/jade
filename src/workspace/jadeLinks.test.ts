import { describe, expect, it } from "vitest";
import { findVault, parseJadeLink } from "./jadeLinks";

describe("jade:// links", () => {
  it("reads open and search links like Obsidian's", () => {
    // Arrange
    const urls = [
      "jade://open?vault=work&file=projects%2FMy%20plan",
      "jade://open?path=%2Fvaults%2Fwork",
      "jade://search?vault=work&query=tag%3A%23todo",
      "jade://open",
      "jade://unknown?vault=work",
      "https://example.com/open",
      "not a url",
    ];

    // Act
    const links = urls.map(parseJadeLink);

    // Assert
    expect(links).toEqual([
      { action: "open", vault: { name: "work" }, file: "projects/My plan" },
      { action: "open", vault: { path: "/vaults/work" }, file: null },
      { action: "search", vault: { name: "work" }, query: "tag:#todo" },
      { action: "open", vault: null, file: null },
      null,
      null,
      null,
    ]);
  });

  it("finds the vault by name, open one first, or takes its path", () => {
    // Arrange
    const recent = ["/vaults/home", "/old/work", "C:\\vaults\\notes"];

    // Act
    const found = [
      findVault({ name: "work" }, "/vaults/work", recent),
      findVault({ name: "work" }, null, recent),
      findVault({ name: "notes" }, null, recent),
      findVault({ name: "missing" }, "/vaults/work", recent),
      findVault({ path: "/elsewhere" }, "/vaults/work", recent),
      findVault(null, "/vaults/work", recent),
    ];

    // Assert
    expect(found).toEqual([
      "/vaults/work",
      "/old/work",
      "C:\\vaults\\notes",
      null,
      "/elsewhere",
      "/vaults/work",
    ]);
  });
});
