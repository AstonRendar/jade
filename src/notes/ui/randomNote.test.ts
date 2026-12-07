import { beforeEach, describe, expect, it } from "vitest";
import { resetStores } from "../../shared/testing/resetStores";
import { useVault } from "../store/vaultStore";
import { openRandomNote } from "./randomNote";

describe("openRandomNote", () => {
  beforeEach(() => {
    resetStores();
    useVault.setState({
      vault: { path: "/vaults/torres", name: "torres" },
      entries: [
        { path: "a.md", kind: "note" },
        { path: "fotos", kind: "folder" },
        { path: "foto.png", kind: "file" },
        { path: "b.md", kind: "note" },
        { path: "c.md", kind: "note" },
      ],
      selected: "a.md",
      tabs: ["a.md"],
    });
  });

  it("opens one of the other notes of the vault", () => {
    // Arrange
    const random = () => 0.99;

    // Act
    openRandomNote(random);

    // Assert
    expect(useVault.getState().selected).toBe("c.md");
  });

  it("does nothing when there is no other note", () => {
    // Arrange
    useVault.setState({ entries: [{ path: "a.md", kind: "note" }] });

    // Act
    openRandomNote(() => 0);

    // Assert
    expect(useVault.getState().selected).toBe("a.md");
  });
});
